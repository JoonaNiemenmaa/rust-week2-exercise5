use std::io;

mod receipt;

use receipt::content::ReceiptContent;
use receipt::product::create_products;

fn main() {
    let store_products = create_products();
    let mut receipt_content = ReceiptContent::new("Imaginary Town General Store");

    loop {
        println!("| 1) Add to cart | 2) Remove most recent product | 3) Purchase |");

        let mut buf = String::new();
        io::stdin()
            .read_line(&mut buf)
            .expect("Failed to read stdin");
        let choice: u32 = match buf.trim().parse() {
            Ok(choice) => choice,
            Err(_) => {
                println!("Parsing error. Was the input a number?");
                continue;
            }
        };

        match choice {
            0 => break,
            1 => receipt_content.add_to_cart(&store_products),
            2 => {
                receipt_content.products.pop();
            }
            3 => {
                receipt_content.purchase();
                break;
            }
            4 => {
                for product in &receipt_content.products {
                    println!("{}, {}", product.name, product.price);
                }
            }
            _ => println!("Unknown choice."),
        }
    }
    println!("Ending program.");
}
