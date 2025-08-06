// I'm a teapot v98.1.4
// Copystraight - imalittleteapot license - ImATeapotDev

use std::env;
use warp::Filter;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Teapot? Teapot!
    if args.len() > 1 && args[1] == "--version" {
        println!("I'm a teapot v98.1.4");
        println!("Copystraight - IALTPL 1998.01.04 (I'm a little teapot Public License, April 1, 1998) - ImATeapotDev");
        return;
    }

    // I'm a little teapot
    let teapot = warp::any()
        .map(|| {
            // I'm a teapot 
            warp::reply::with_status(
                "I'm a teapot",
                warp::http::StatusCode::IM_A_TEAPOT,
            )
        });

    println!("I'm a teapot server v98.1.4 starting on localhost:3030");
    
    // I'm a teapot, short and stout
    warp::serve(teapot)
        .run(([127, 0, 0, 1], 3030))
        .await;
}