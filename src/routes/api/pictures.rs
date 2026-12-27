use actix_web::{error, web, HttpResponse, Responder, Result as AResult};
use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine};

use crate::db::{pictures::get_picture_by_id, DbPool};

async fn get_picture(path: web::Path<String>, pool: web::Data<DbPool>) -> AResult<impl Responder> {
    let picture_id = path.into_inner();

    let picture = get_picture_by_id(&**pool, &picture_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    if let Some(picture) = picture {
        let mut img = format!(
            "data:{};base64,",
            picture.mime.unwrap_or(String::from("image/jpeg"))
        );

        BASE64_STANDARD.encode_string(picture.image_data, &mut img);

        Ok(HttpResponse::Ok().body(img))
    } else {
        Ok(HttpResponse::Ok().body("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAACAAQMAAAD58POIAAAAAXNSR0IArs4c6QAAAAZQTFRFT2eBepOuF/rBxQAAAUxJREFUSMft1D1qwzAUB/AXNHiLLqDah+hiqMBXcuiiocQKgnbr3CEH6agkB+gVXukF3uglUWWcONJLoEM7dMh/0w8h3gcI4Ja/CUoLRXrGBoscOmLQcyCTwgw/sZYp+AjzHLxmsOXwoVIQEdZlCjaCYqAYeJ1B2HtdBZygCHvUDYM6haE7kw0IsO8ZdMSgQQZVPuRb/mWEb6VPty+wbYhB12dArXmCFlIglcF7iyWHeQZvCwbrH+F14SUDzOGZ33jhb1yAo0vIS18RcTCaQddnYKkhBtKn8PtUwS8By1K4wwk2wWJZCRf8EXbBjzDuToHYYQTnHB2hsCPYCSC2f7dz1kzQjlAfQQ6gLuDLWX0dqsMcTITHM0gO4417/sbDFajTwlSVApEaYCrdDiDPzYkNGh1hNUHwXR9hGtAs2IZUcRqhAliCxAiH20/xDU7I5BRNJ7lxAAAAAElFTkSuQmCC"))
    }
}

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::resource("/{asset_id}").route(web::get().to(get_picture)));
}
