use psp_core::ge::render::{Primitive, Vertex};

pub fn normalize(primitive: Primitive, vertices: &[Vertex]) -> Vec<Vertex> {
    match primitive {
        Primitive::Triangles => vertices.to_vec(),
        Primitive::Rectangles => rectangles_to_triangles(vertices),
        Primitive::TriangleStrip => triangle_strip_to_triangles(vertices),
        Primitive::TriangleFan => triangle_fan_to_triangles(vertices),
        _ => {
            tracing::error!("unsupported primitive {primitive:?}");
            Vec::new()
        }
    }
}

fn triangle_strip_to_triangles(vertices: &[Vertex]) -> Vec<Vertex> {
    let mut triangles = Vec::with_capacity(vertices.len().saturating_sub(2) * 3);
    for i in 0..vertices.len().saturating_sub(2) {
        if i % 2 == 0 {
            triangles.push(vertices[i]);
            triangles.push(vertices[i + 1]);
            triangles.push(vertices[i + 2]);
        } else {
            triangles.push(vertices[i + 1]);
            triangles.push(vertices[i]);
            triangles.push(vertices[i + 2]);
        }
    }
    triangles
}

fn triangle_fan_to_triangles(vertices: &[Vertex]) -> Vec<Vertex> {
    let mut triangles = Vec::with_capacity(vertices.len().saturating_sub(2) * 3);
    for i in 1..vertices.len().saturating_sub(1) {
        triangles.push(vertices[0]);
        triangles.push(vertices[i]);
        triangles.push(vertices[i + 1]);
    }
    triangles
}

fn rectangles_to_triangles(vertices: &[Vertex]) -> Vec<Vertex> {
    let (rectangles, _) = vertices.as_chunks::<2>();
    rectangles
        .iter()
        .flat_map(|[start, end]| {
            let corner = |horizontal: &Vertex, vertical: &Vertex| Vertex {
                position: [
                    horizontal.position[0],
                    vertical.position[1],
                    end.position[2],
                    end.position[3],
                ],
                color: end.color,
                uv: [horizontal.uv[0], vertical.uv[1]],
            };

            [
                corner(start, start),
                corner(end, start),
                corner(start, end),
                corner(end, start),
                corner(end, end),
                corner(start, end),
            ]
        })
        .collect()
}
