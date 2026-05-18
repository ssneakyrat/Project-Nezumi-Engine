pub fn get_terrain_texture_path(filename: &str) -> std::path::PathBuf {
    let mut path = std::env::current_dir().unwrap();
    if path.ends_with("src-tauri") {
        path.pop();
    }
    path.join("res").join("terrain").join(filename)
}

pub fn load_texture(device: &wgpu::Device, queue: &wgpu::Queue, path: &std::path::Path, label: &str) -> wgpu::TextureView {
    let img = image::open(path).expect(&format!("Failed to load texture: {:?}", path));
    let rgba = img.to_rgba8();
    let dimensions = rgba.dimensions();

    let size = wgpu::Extent3d {
        width: dimensions.0,
        height: dimensions.1,
        depth_or_array_layers: 1,
    };

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &rgba,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(4 * dimensions.0),
            rows_per_image: Some(dimensions.1),
        },
        size,
    );

    texture.create_view(&wgpu::TextureViewDescriptor::default())
}
