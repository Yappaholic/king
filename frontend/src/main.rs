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

fn update_order(orders: Vec<OrderData>, order_id: i32) -> Vec<OrderData> {
    if orders.is_empty() {
        return Vec::new();
    }
    orders
        .iter()
        .filter(|order| order.id != order_id)
        .map(|e| e.to_owned())
        .collect::<Vec<OrderData>>()
}

fn main() -> Result<(), PlatformError> {
    let mut orders: Vec<OrderData> = get_orders();
    let main_window = MainWindow::new()?;
    let main_window_weak = main_window.as_weak();

    main_window.set_orders(to_slint_rc_p(&mut orders));

    main_window.on_get_all_orders(move || to_slint_rc(get_orders()));

    main_window.global::<Signal>().on_updateOrder(move |id| {
        let main_window = main_window_weak.unwrap();
        let orders: Vec<OrderData> = main_window
            .get_orders()
            .as_any()
            .downcast_ref::<VecModel<OrderData>>()
            .unwrap()
            .iter()
            .collect::<Vec<_>>();
        let new_orders = update_order(orders, id);
        main_window.set_orders(to_slint_rc(new_orders));
        //std::process::exit(1);
    });

    main_window.run()
}
