// [SIMPLIFY-1A] Упрощение OBJ-меша с защитой UV-швов, границ материалов и
// открытых границ. Отдельное от parse_obj_str представление: вершина = уникальная
// тройка (позиция, uv, материал) — углы по разные стороны UV-шва остаются разными
// вершинами и не могут схлопнуться; шовные вершины и вершины открытых рёбер
// дополнительно защищены vertex_lock в meshopt.
use meshopt::packing::DecodePosition;
use meshopt::simplify::{simplify_with_locks_decoder, SimplifyOptions};
use serde_json::json;
use std::collections::HashMap;
use std::time::Instant;

const NO_UV: usize = usize::MAX;
const NO_MAT: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct SimVertex {
    pos: [f32; 3],    // позиция для meshopt
    pos_idx: usize,   // индекс в исходных f64-позициях (точный вывод OBJ)
    uv_idx: usize,    // индекс в исходных vt (NO_UV, если у угла нет vt)
    mat: u32,         // индекс материала (NO_MAT, если usemtl не встречался)
}

impl DecodePosition for SimVertex {
    fn decode_position(&self) -> [f32; 3] { self.pos }
}

struct ParsedObj {
    positions: Vec<[f64; 3]>,
    uvs: Vec<[f64; 2]>,
    material_names: Vec<String>,
    face_v: Vec<[usize; 3]>,
    face_t: Vec<[usize; 3]>,
    face_mat: Vec<u32>,
    used_vt: bool,
}

fn fix0(x: f64) -> f64 { if x == 0.0 { 0.0 } else { x } }

fn parse_idx(tok: &str, count: usize, line_no: usize, what: &str) -> Result<usize, String> {
    let raw: i64 = tok.trim().parse()
        .map_err(|_| format!("строка {}: неверный индекс {} '{}'", line_no, what, tok))?;
    let i = if raw < 0 { count as i64 + raw } else { raw - 1 };
    if count == 0 || i < 0 || i as usize >= count {
        return Err(format!("строка {}: индекс {} = {} вне диапазона (доступно {})", line_no, what, raw, count));
    }
    Ok(i as usize)
}

fn parse_num(tok: &str, line_no: usize, what: &str) -> Result<f64, String> {
    tok.trim().parse::<f64>()
        .map_err(|_| format!("строка {}: неверное число в {} '{}'", line_no, what, tok))
}

fn parse_obj_for_simplify(text: &str) -> Result<ParsedObj, String> {
    let mut positions: Vec<[f64; 3]> = Vec::new();
    let mut uvs: Vec<[f64; 2]> = Vec::new();
    let mut material_names: Vec<String> = Vec::new();
    let mut cur_mat: u32 = NO_MAT;
    let mut face_v: Vec<[usize; 3]> = Vec::new();
    let mut face_t: Vec<[usize; 3]> = Vec::new();
    let mut face_mat: Vec<u32> = Vec::new();
    let mut used_vt = false;
    for (li, line) in text.lines().enumerate() {
        let line_no = li + 1;
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') { continue; }
        let mut it = t.split_whitespace();
        let tag = it.next().unwrap_or("");
        match tag {
            "v" => {
                let c: Vec<&str> = it.collect();
                if c.len() < 3 { return Err(format!("строка {}: v: меньше 3 координат", line_no)); }
                let x = parse_num(c[0], line_no, "v")?;
                let y = parse_num(c[1], line_no, "v")?;
                let z = parse_num(c[2], line_no, "v")?;
                positions.push([fix0(x), fix0(y), fix0(z)]);
            }
            "vt" => {
                let c: Vec<&str> = it.collect();
                if c.len() < 2 { return Err(format!("строка {}: vt: меньше 2 координат", line_no)); }
                let u = parse_num(c[0], line_no, "vt")?;
                let v = parse_num(c[1], line_no, "vt")?;
                uvs.push([fix0(u), fix0(v)]);
            }
            // vn не читаем: нормали пересчитываются после упрощения
            "usemtl" => {
                let name = t["usemtl".len()..].trim().to_string();
                if name.is_empty() { continue; }
                cur_mat = match material_names.iter().position(|m| m == &name) {
                    Some(i) => i as u32,
                    None => { material_names.push(name); (material_names.len() - 1) as u32 }
                };
            }
            "f" => {
                let c: Vec<&str> = it.collect();
                if c.len() < 3 { return Err(format!("строка {}: f: меньше 3 вершин", line_no)); }
                let mut corners: Vec<(usize, usize)> = Vec::with_capacity(c.len());
                for tok in &c {
                    let mut p = tok.split('/');
                    let vpart = p.next().unwrap_or("");
                    let tpart = p.next().unwrap_or("");
                    let vi = parse_idx(vpart, positions.len(), line_no, "v")?;
                    let ti = if tpart.is_empty() { NO_UV } else { parse_idx(tpart, uvs.len(), line_no, "vt")? };
                    if ti != NO_UV { used_vt = true; }
                    corners.push((vi, ti));
                }
                // фан-триангуляция полигонов > 3 вершин
                for k in 1..corners.len() - 1 {
                    face_v.push([corners[0].0, corners[k].0, corners[k + 1].0]);
                    face_t.push([corners[0].1, corners[k].1, corners[k + 1].1]);
                    face_mat.push(cur_mat);
                }
            }
            _ => {}
        }
    }
    if positions.is_empty() || face_v.is_empty() {
        return Err(format!("OBJ не содержит треугольников: вершин={}, граней={}", positions.len(), face_v.len()));
    }
    Ok(ParsedObj { positions, uvs, material_names, face_v, face_t, face_mat, used_vt })
}

type PKey = ([u64; 3], [u64; 2], u32);

fn pos_bits(p: [f64; 3]) -> [u64; 3] { [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()] }

struct Welded {
    verts: Vec<SimVertex>,
    tris: Vec<[u32; 3]>,
    skipped_degenerate: usize,
}

fn weld(p: &ParsedObj) -> Result<Welded, String> {
    let mut key_map: HashMap<PKey, u32> = HashMap::new();
    let mut verts: Vec<SimVertex> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();
    let mut skipped = 0usize;
    for fi in 0..p.face_v.len() {
        let m = p.face_mat[fi];
        let mut t = [0u32; 3];
        for k in 0..3 {
            let vi = p.face_v[fi][k];
            let ti = p.face_t[fi][k];
            let uk: [u64; 2] = if ti == NO_UV {
                [u64::MAX, u64::MAX]
            } else {
                [p.uvs[ti][0].to_bits(), p.uvs[ti][1].to_bits()]
            };
            let key: PKey = (pos_bits(p.positions[vi]), uk, m);
            let vid = match key_map.get(&key) {
                Some(&v) => v,
                None => {
                    if verts.len() >= u32::MAX as usize {
                        return Err("слишком много уникальных вершин для u32-индексации".to_string());
                    }
                    let id = verts.len() as u32;
                    let pos64 = p.positions[vi];
                    verts.push(SimVertex {
                        pos: [pos64[0] as f32, pos64[1] as f32, pos64[2] as f32],
                        pos_idx: vi,
                        uv_idx: ti,
                        mat: m,
                    });
                    key_map.insert(key, id);
                    id
                }
            };
            t[k] = vid;
        }
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] { skipped += 1; continue; }
        tris.push(t);
    }
    Ok(Welded { verts, tris, skipped_degenerate: skipped })
}

/// vertex_lock: 1) вершины открытых рёбер; 2) дубли позиций (= UV-швы и
/// границы материалов в сваренном представлении).
fn compute_locks(w: &Welded, p: &ParsedObj) -> (Vec<bool>, usize) {
    let mut lock = vec![false; w.verts.len()];
    let mut ec: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &w.tris {
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            let key = if a < b { (a, b) } else { (b, a) };
            *ec.entry(key).or_insert(0) += 1;
        }
    }
    for ((a, b), c) in &ec {
        if *c == 1 { lock[*a as usize] = true; lock[*b as usize] = true; }
    }
    let mut by_pos: HashMap<[u64; 3], Vec<u32>> = HashMap::new();
    for (i, v) in w.verts.iter().enumerate() {
        by_pos.entry(pos_bits(p.positions[v.pos_idx])).or_default().push(i as u32);
    }
    for group in by_pos.values() {
        if group.len() > 1 { for &g in group { lock[g as usize] = true; } }
    }
    let locked = lock.iter().filter(|&&l| l).count();
    (lock, locked)
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm3(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l < 1e-12 { [0.0, 0.0, 1.0] } else { [v[0] / l, v[1] / l, v[2] / l] }
}

fn protect_small_materials(w: &Welded, p: &ParsedObj, lock: &mut [bool], n_total: usize) -> Vec<String> {
    // [SIMPLIFY-1B] мелкие детали (глаза и пр.): материалы с <1% суммарной
    // площади или <0.5% числа треугольников защищаем целиком — иначе meshopt
    // схлопывает их до границы, и текстура теряется вместе с гранями.
    let mut cnt: HashMap<u32, usize> = HashMap::new();
    let mut area: HashMap<u32, f64> = HashMap::new();
    for t in &w.tris {
        let m = w.verts[t[0] as usize].mat;
        *cnt.entry(m).or_insert(0) += 1;
        let pa = p.positions[w.verts[t[0] as usize].pos_idx];
        let pb = p.positions[w.verts[t[1] as usize].pos_idx];
        let pc = p.positions[w.verts[t[2] as usize].pos_idx];
        let cr = cross3(sub3(pb, pa), sub3(pc, pa));
        let a = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt() * 0.5;
        *area.entry(m).or_insert(0.0) += a;
    }
    let total_area: f64 = area.values().sum();
    let mut prot: Vec<u32> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for (&m, &c) in &cnt {
        let share = if total_area > 0.0 { area[&m] / total_area } else { 0.0 };
        let tiny_area = share < 0.01;
        let tiny_count = (c as f64) < (n_total as f64 * 0.005);
        if tiny_area || tiny_count {
            prot.push(m);
            let name = if m != NO_MAT {
                p.material_names.get(m as usize).cloned().unwrap_or_else(|| format!("mat{}", m))
            } else {
                "_no_material".to_string()
            };
            names.push(format!("{}: {} тр., {:.2}% площади", name, c, share * 100.0));
        }
    }
    for t in &w.tris {
        let m = w.verts[t[0] as usize].mat;
        if prot.contains(&m) {
            for k in 0..3 { lock[t[k] as usize] = true; }
        }
    }
    names
}
/// [SIMPLIFY-1A] OBJ-текст + целевое число треугольников -> упрощённый OBJ + статистика.
pub fn simplify_obj_text(obj_text: &str, target_faces: usize) -> Result<serde_json::Value, String> {
    let t0 = Instant::now();
    let target_faces = target_faces.clamp(100, 200_000);
    let p = parse_obj_for_simplify(obj_text)?;
    let w = weld(&p)?;
    let n_orig = w.tris.len();
    println!("[simplify] исходные треугольники: {} (вырожденных пропущено: {})", n_orig, w.skipped_degenerate);

    if target_faces >= n_orig {
        let ms = t0.elapsed().as_millis() as u64;
        println!("[simplify] целевые треугольники: {} >= {} — OBJ возвращён без изменений; время: {} мс", target_faces, n_orig, ms);
        return Ok(json!({
            "obj": obj_text, "faces_original": n_orig, "faces_result": n_orig,
            "removed": 0, "percent_removed": 0.0, "elapsed_ms": ms, "changed": false
        }));
    }

    let (mut lock, locked0) = compute_locks(&w, &p);
    let prot = protect_small_materials(&w, &p, &mut lock, n_orig);
    let locked = lock.iter().filter(|&&l| l).count();
    println!("[simplify] вершин (уникальных pos+uv+mat): {}, защищено vertex_lock: {} (до защиты мелких деталей: {})", w.verts.len(), locked, locked0);
    for nm in &prot { println!("[simplify] защищаю мелкий материал: {}", nm); }
    let indices: Vec<u32> = w.tris.iter().flat_map(|t| t.iter().copied()).collect();
    let out = simplify_with_locks_decoder(&indices, &w.verts, &lock, target_faces * 3, 0.01, SimplifyOptions::None);
    let n_out = out.len() / 3;
    println!("[simplify] целевые треугольники: {}", target_faces);
    println!("[simplify] полученные треугольники: {}", n_out);
    println!("[simplify] удалённые треугольники: {}", n_orig.saturating_sub(n_out));
    if out.len() < 3 {
        return Err("упрощение не дало результата: meshopt вернул 0 треугольников (возможно, все вершины защищены швами/границами)".to_string());
    }
    if n_out >= n_orig {
        let ms = t0.elapsed().as_millis() as u64;
        println!("[simplify] сокращение невозможно (швы/границы защищены) — OBJ возвращён без изменений; время: {} мс", ms);
        return Ok(json!({
            "obj": obj_text, "faces_original": n_orig, "faces_result": n_orig,
            "removed": 0, "percent_removed": 0.0, "elapsed_ms": ms, "changed": false
        }));
    }

    let mut new_of_old: Vec<u32> = vec![u32::MAX; w.verts.len()];
    let mut new_pos: Vec<usize> = Vec::new();
    for &v in out.iter() {
        let vi = v as usize;
        if new_of_old[vi] == u32::MAX {
            new_of_old[vi] = new_pos.len() as u32;
            new_pos.push(vi);
        }
    }
    let mut new_tris: Vec<[u32; 3]> = Vec::new();
    let mut new_mat: Vec<u32> = Vec::new();
    for chunk in out.chunks_exact(3) {
        let a = new_of_old[chunk[0] as usize];
        let b = new_of_old[chunk[1] as usize];
        let c = new_of_old[chunk[2] as usize];
        if a == b || b == c || a == c { continue; }
        new_tris.push([a, b, c]);
        new_mat.push(w.verts[chunk[0] as usize].mat);
    }
    let mut surv: HashMap<u32, usize> = HashMap::new();
    for &m in &new_mat { *surv.entry(m).or_insert(0) += 1; }
    for (i, name) in p.material_names.iter().enumerate() {
        match surv.get(&(i as u32)) {
            Some(&c) => println!("[simplify] материал {}: осталось {} граней", name, c),
            None => println!("[simplify] ВНИМАНИЕ: материал {} полностью исчез при упрощении", name),
        }
    }
    if new_tris.is_empty() {
        return Err("упрощение дало только вырожденные треугольники".to_string());
    }

    let mut vt_of_new: Vec<usize> = Vec::new();
    let mut vt_remap: HashMap<usize, usize> = HashMap::new();
    if p.used_vt {
        for &ovi in &new_pos {
            let ti = w.verts[ovi].uv_idx;
            if ti != NO_UV && !vt_remap.contains_key(&ti) {
                vt_remap.insert(ti, vt_of_new.len());
                vt_of_new.push(ti);
            }
        }
    }

    let mut acc: Vec<[f64; 3]> = vec![[0.0, 0.0, 0.0]; new_pos.len()];
    for t in &new_tris {
        let pa = p.positions[w.verts[new_pos[t[0] as usize]].pos_idx];
        let pb = p.positions[w.verts[new_pos[t[1] as usize]].pos_idx];
        let pc = p.positions[w.verts[new_pos[t[2] as usize]].pos_idx];
        let n = cross3(sub3(pb, pa), sub3(pc, pa));
        for k in 0..3 {
            let ni = t[k] as usize;
            acc[ni][0] += n[0]; acc[ni][1] += n[1]; acc[ni][2] += n[2];
        }
    }
    let normals: Vec<[f64; 3]> = acc.iter().map(|&n| norm3(n)).collect();

    let mut s = String::with_capacity(1 << 20);
    s.push_str(&format!(
        "# pepakura-next [SIMPLIFY-1A]: faces {} -> {}, target {}, error budget 1%\n",
        n_orig, new_tris.len(), target_faces
    ));
    for &ovi in &new_pos {
        let pp = p.positions[w.verts[ovi].pos_idx];
        s.push_str(&format!("v {} {} {}\n", pp[0], pp[1], pp[2]));
    }
    for &ti in &vt_of_new {
        let uv = p.uvs[ti];
        s.push_str(&format!("vt {} {}\n", uv[0], uv[1]));
    }
    for n in &normals {
        s.push_str(&format!("vn {} {} {}\n", n[0], n[1], n[2]));
    }
    let mut groups: HashMap<u32, Vec<usize>> = HashMap::new();
    for (ti, &m) in new_mat.iter().enumerate() { groups.entry(m).or_default().push(ti); }
    let mut order: Vec<u32> = (0..p.material_names.len() as u32).collect();
    order.push(NO_MAT);
    let mut emitted = 0usize;
    for m in order {
        let tris = match groups.get(&m) { Some(t) => t, None => continue };
        if tris.is_empty() { continue; }
        if m != NO_MAT {
            s.push_str(&format!("g {}\n", p.material_names[m as usize]));
            s.push_str(&format!("usemtl {}\n", p.material_names[m as usize]));
        } else {
            s.push_str("g _no_material\n");
        }
        for &ti in tris {
            let t = new_tris[ti];
            let mut line = String::from("f");
            for k in 0..3 {
                let vid = t[k] as usize;
                let ovi = new_pos[vid];
                let ti_old = w.verts[ovi].uv_idx;
                if p.used_vt && ti_old != NO_UV {
                    line.push_str(&format!(" {}/{}/{}", vid + 1, vt_remap[&ti_old] + 1, vid + 1));
                } else {
                    line.push_str(&format!(" {}//{}", vid + 1, vid + 1));
                }
            }
            s.push_str(&line);
            s.push('\n');
            emitted += 1;
        }
    }
    let ms = t0.elapsed().as_millis() as u64;
    let percent = ((n_orig - emitted) as f64 * 100.0 / n_orig as f64 * 100.0).round() / 100.0;
    println!("[simplify] время: {} мс", ms);
    println!("[simplify] OBJ готов: вершин={}, vt={}, vn={}, граней={}", new_pos.len(), vt_of_new.len(), normals.len(), emitted);
    Ok(json!({
        "obj": s, "faces_original": n_orig, "faces_result": emitted,
        "removed": n_orig.saturating_sub(emitted), "percent_removed": percent,
        "elapsed_ms": ms, "changed": true
    }))
}
