fn main() -> std::io::Result<()> {
    winresource::WindowsResource::new()
        .set("ProductName", "Process Simulator")
        .set("FileDescription", "Process Simulator")
        .compile()
}
