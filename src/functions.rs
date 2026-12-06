use axum::{
    response::Html,
};
















// 功能实现、页面跳转、json返回、
pub async fn home() -> Html<&'static str> {
    Html(include_str!("pages/home.html"))
}

pub async fn announcement_one() -> Html<&'static str> {
    Html(include_str!("pages/announcement-one.html"))
}

pub async fn announcement_two() -> Html<&'static str> {
    Html(include_str!("pages/announcement-two.html"))
}
