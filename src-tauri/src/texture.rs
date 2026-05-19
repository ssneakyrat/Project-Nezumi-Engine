use crate::asset::AssetPack;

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

pub fn load_texture_from_memory(device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8], label: &str) -> wgpu::TextureView {
    let img = image::load_from_memory(bytes).expect(&format!("Failed to parse texture from memory for: {}", label));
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

pub fn load_texture_from_pack_or_file(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    filename: &str,
    label: &str,
    asset_pack: &Option<AssetPack>,
) -> wgpu::TextureView {
    let internal_path = if filename.starts_with("terrain/") {
        filename.to_string()
    } else {
        format!("terrain/{}", filename)
    };

    if let Some(pack) = asset_pack {
        match pack.read_asset(&internal_path) {
            Ok(bytes) => {
                println!("Loaded texture '{}' (UUID: {}) from package", filename, 
                    pack.entries_by_path.get(&internal_path).map(|e| e.uuid.to_string()).unwrap_or_default());
                return load_texture_from_memory(device, queue, &bytes, label);
            }
            Err(e) => {
                eprintln!("Failed to read '{}' from package: {}, falling back to loose files", internal_path, e);
            }
        }
    }

    let clean_filename = if filename.starts_with("terrain/") {
        filename.strip_prefix("terrain/").unwrap()
    } else {
        filename
    };
    let loose_path = get_terrain_texture_path(clean_filename);
    load_texture(device, queue, &loose_path, label)
}

pub fn create_solid_color_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    color: [u8; 4],
    label: &str,
) -> wgpu::TextureView {
    let size = wgpu::Extent3d {
        width: 1,
        height: 1,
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
        &color,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(4),
            rows_per_image: Some(1),
        },
        size,
    );

    texture.create_view(&wgpu::TextureViewDescriptor::default())
}
