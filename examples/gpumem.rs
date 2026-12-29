// a test job for the recurse sparks: it asks for more gpu memory than a job may have.
// allocates GPUMEM_MB of gpu buffers in 128 MiB pieces, writes to each one, holds for GPUMEM_HOLD seconds.
use pleasant::{Buffer, Gpu};

fn main() -> anyhow::Result<()> {
    let total_mb: usize = std::env::var("GPUMEM_MB")?.parse()?;
    let hold: u64 = std::env::var("GPUMEM_HOLD")?.parse()?;

    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let info = adapter.get_info();
    println!(
        "adapter: name={:?} backend={:?} type={:?} driver={:?} driver_info={:?} vendor={:#x} device={:#x}",
        info.name, info.backend, info.device_type, info.driver, info.driver_info, info.vendor, info.device
    );
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
    let gpu = Gpu::from_wgpu(device, queue);

    let piece_mb = 128usize;
    let words = piece_mb * 1024 * 1024 / 4;
    let data: Vec<u32> = (0..words as u32).collect();
    let mut held = Vec::new();
    let mut done = 0usize;
    while done < total_mb {
        let buffer = Buffer::<u32>::zeros(&gpu, words)?;
        buffer.copy_from_slice(&data)?;
        gpu.wait()?;
        held.push(buffer);
        done += piece_mb;
        println!("allocated and written: {done} MiB");
    }
    println!("holding {done} MiB for {hold} s");
    std::thread::sleep(std::time::Duration::from_secs(hold));
    let last = held.last().unwrap().to_vec()?;
    println!("read back last piece: {} words, last={}", last.len(), last[last.len() - 1]);
    println!("done");
    Ok(())
}
