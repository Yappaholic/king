// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use slint::{Model, ModelRc, PlatformError, VecModel, Weak};
use std::rc::Rc;

slint::include_modules!();

fn to_slint_rc_p<T: Clone + 'static>(vec: &mut [T]) -> ModelRc<T> {
    Rc::new(VecModel::from(vec.to_owned())).into()
}

fn to_slint_rc<T: Clone + 'static>(vec: Vec<T>) -> ModelRc<T> {
    Rc::new(VecModel::from(vec)).into()
}

fn get_orders() -> Vec<OrderData> {
    let foods: Vec<Food> = vec![Food {
        name: "Whopper".into(),
        modifiers: to_slint_rc(Vec::new()),
    }];

    let orders = vec![
        OrderData {
            done: false,
            id: 0,
            order_type: OrderType::ToGo,
            foods: to_slint_rc(foods.clone()),
        },
        OrderData {
            done: false,
            id: 5,
            order_type: OrderType::ToGo,
            foods: to_slint_rc(foods.clone()),
        },
    ];

    orders
}

fn remove_order(orders: Vec<OrderData>, order_id: i32) -> Vec<OrderData> {
    if orders.is_empty() {
        return Vec::new();
    }
    orders
        .iter()
        .filter(|order| order.id != order_id)
        .map(|e| e.to_owned())
        .collect::<Vec<OrderData>>()
}

fn order_done(orders: Vec<OrderData>, id: i32) -> Vec<OrderData> {
    if orders.is_empty() {
        return Vec::new();
    }
    orders
        .iter()
        .map(|order| {
            if order.id == id {
                let mut new_order = order.to_owned();
                new_order.done = true;
                new_order
            } else {
                let new_order = order.to_owned();
                new_order
            }
        })
        .collect()
}

fn update_orders(main_window: &Weak<MainWindow>, id: i32) -> Result<(), String> {
    let main_window = match main_window.upgrade() {
        Some(val) => val,
        None => return Err(String::from("Can't upgrade a weak pointer in update_order")),
    };

    let orders: Vec<OrderData> = match main_window
        .get_orders()
        .as_any()
        .downcast_ref::<VecModel<OrderData>>()
    {
        Some(val) => val.iter().collect::<Vec<_>>(),
        None => return Err(String::from("Can't convert orders from model to vec")),
    };

    let new_orders = if orders.iter().any(|e| e.id == id && e.done == true) {
        remove_order(orders, id)
    } else {
        order_done(orders, id)
    };
    main_window.set_orders(to_slint_rc(new_orders));
    Ok(())
}

fn main() -> Result<(), PlatformError> {
    let mut orders: Vec<OrderData> = get_orders();
    let main_window = MainWindow::new()?;
    let window_weak1 = main_window.as_weak();
    let window_weak2 = window_weak1.clone();

    main_window.set_orders(to_slint_rc_p(&mut orders));

    main_window.on_get_all_orders(move || {
        let main_window = window_weak1.upgrade().unwrap();
        let orders = to_slint_rc(get_orders());
        main_window.set_orders(orders.clone());
        orders
    });

    main_window.global::<Signal>().on_updateOrder(move |id| {
        match update_orders(&window_weak2, id) {
            Ok(()) => {}
            Err(err) => println!("Error on update_order: {}", err),
        };
    });

    main_window.run()
}
