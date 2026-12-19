use app::App;

mod app;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?; //当程序出错或崩溃时，终端会打印出更清晰、带颜色的诊断信息，而不是默认的单调输出

    let _ = ratatui::run(|terminal| App::default().run(terminal));

    Ok(())
}

// fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
//     loop {
//         terminal.draw(render)?;
//         if crossterm::event::read()?.is_key_press() {
//             break Ok(());
//         }
//     }
// }

// fn render(frame: &mut Frame) {
//     frame.render_widget("hello world", frame.area());
// }
