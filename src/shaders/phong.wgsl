// Модель освещения Фонга для одного точечного источника:
// I = La·Ma + Ld·Md·cos(α) + Ls·Ms·cosᵖ(β) + Me.

#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::view

struct PhongMaterial {
    diffuse: vec4<f32>,
    ambient: vec4<f32>,
    specular: vec4<f32>,
    emission: vec4<f32>,
    shininess: f32,
};

struct Light {
    position: vec4<f32>,
    ambient: vec4<f32>,
    diffuse: vec4<f32>,
    specular: vec4<f32>,
    enabled: vec4<f32>,
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> material: PhongMaterial;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<uniform> light: Light;

// Перевод из sRGB в линейное пространство. Кадр записывается в текстуру
// sRGB, и видеокарта при записи выполняет обратное преобразование, поэтому
// на экран попадают ровно те значения, что посчитаны по формуле Фонга.
fn srgb_to_linear(color: vec3<f32>) -> vec3<f32> {
    let low = color / 12.92;
    let high = pow((color + 0.055) / 1.055, vec3<f32>(2.4));
    return select(high, low, color <= vec3<f32>(0.04045));
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let position = mesh.world_position.xyz;

    let n = normalize(mesh.world_normal);
    let l = normalize(light.position.xyz - position);
    let v = normalize(view.world_position - position);
    let r = reflect(-l, n);

    let cos_alpha = max(dot(n, l), 0.0);

    var specular_factor = 0.0;
    if cos_alpha > 0.0 {
        specular_factor = pow(max(dot(r, v), 0.0), max(material.shininess, 1.0));
    }

    let ambient = light.ambient.rgb * material.ambient.rgb;
    let diffuse = light.diffuse.rgb * material.diffuse.rgb * cos_alpha;
    let specular = light.specular.rgb * material.specular.rgb * specular_factor;
    let emission = material.emission.rgb;

    let color = ambient * light.enabled.x
        + diffuse * light.enabled.y
        + specular * light.enabled.z
        + emission * light.enabled.w;

    return vec4<f32>(srgb_to_linear(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0))), material.diffuse.a);
}
