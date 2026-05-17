use equationsolver::{solve_linear_equation, solve_quadratic_equation};
use inquire::{Select, Text};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let option_mode = [1, 2];
    println!("Các mode 3, 4 sẽ được implement sau (tương ứng với phương trình bậc 3, bậc 4)");
    println!("Còn các mode từ 5 trở lên sẽ KHÔNG được implement (vì phương trình bậc 5 trở lên không có công thức nghiệm tổng quát).");
    println!("Hiện tại ở mode 2 còn có bug, đó là vì một lí do nào đó, khi b = 0 và c = 0 thì kết quả lại là -0. Mong thông cảm nha :D");
    println!("========================================================================================================================");
    let choice = Select::new("Chọn một mode (1 hoặc 2):", option_mode.to_vec()).prompt()?;
    if choice == 1 {
        println!("Giải phương trình dạng ax + b = 0 (a != 0)");
        let a = Text::new("Nhập số a: ").prompt()?.parse::<f64>()?;
        let b = Text::new("Nhập số b: ").prompt()?.parse::<f64>()?;
        match solve_linear_equation(a, b) {
            None => println!("a phải khác 0!"),
            Some(x) => println!("Phương trình có nghiệm x = {}", x),
        }
    } else {
        println!("Giải phương trình dạng ax² + bx + c = 0 (a != 0)");
        let a = Text::new("Nhập số a: ").prompt()?.parse::<f64>()?;
        let b = Text::new("Nhập số b: ").prompt()?.parse::<f64>()?;
        let c = Text::new("Nhập số c: ").prompt()?.parse::<f64>()?;
        match solve_quadratic_equation(a, b, c) {
            None => println!(
                "Phương trình {}x² {} {}x {} {} = 0 vô nghiệm",
                a,
                if b < 0f64 { "-" } else { "+" },
                if b < 0f64 { -b } else { b },
                if c < 0f64 { "-" } else { "+" },
                if c < 0f64 { -c } else { c }
            ),

            Some((x1, x2)) => {
                if x1 == x2 {
                    println!(
                        "Phương trình {}x² {} {}x {} {} = 0 có nghiệm kép: x₁ = x₂ = {}",
                        a,
                        if b < 0f64 { "-" } else { "+" },
                        if b < 0f64 { -b } else { b },
                        if c < 0f64 { "-" } else { "+" },
                        if c < 0f64 { -c } else { c },
                        x2
                    )
                } else {
                    println!(
                        "Phương trình {}x² {} {}x {} {} = 0 có hai nghiệm phân biệt:\n{}{}\n{}{}",
                        a,
                        if b < 0f64 { "-" } else { "+" },
                        if b < 0f64 { -b } else { b },
                        if c < 0f64 { "-" } else { "+" },
                        if c < 0f64 { -c } else { c },
                        "x₁ = ",
                        x1,
                        "x₂ = ",
                        x2
                    )
                }
            }
        }
    }
    Ok(())
}
