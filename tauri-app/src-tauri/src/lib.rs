use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlPool;
use sqlx::FromRow;
use tauri::{State, Manager};

// 1. Define the User struct
// We derive Serialize so we can send it to the Frontend
// We derive FromRow so SQLx can map database rows to this struct
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
}

// 2. Define the Application State to hold the DB Pool
struct AppState {
    db: MySqlPool,
}

// READ: Get all users
#[tauri::command]
async fn get_users(state: State<'_, AppState>) -> Result<Vec<User>, String> {
    let users = sqlx::query_as::<_, User>("SELECT id, name, email FROM users")
        .fetch_all(&state.db)
        .await
        .map_err(|e| e.to_string())?;

    Ok(users)
}

// CREATE: Add a user
#[tauri::command]
async fn create_user(state: State<'_, AppState>, name: String, email: String) -> Result<i32, String> {
    let result = sqlx::query("INSERT INTO users (name, email) VALUES (?, ?)")
        .bind(name)
        .bind(email)
        .execute(&state.db)
        .await
        .map_err(|e| e.to_string())?;

    // Return the ID of the new row
    Ok(result.last_insert_id() as i32)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        // 3. Setup the Database Connection
        .setup(|app| {
            // We use block_on because setup is synchronous, but connecting is async
            tauri::async_runtime::block_on(async {
                let db_url = "mysql://root:Tamora34...@localhost/tauri_demo";
                let pool = MySqlPool::connect(db_url).await.expect("Failed to connect to DB");

                // Manage the state so commands can access it
                app.manage(AppState { db: pool });
            });
            Ok(())
        })
        // 4. Register commands
        .invoke_handler(tauri::generate_handler![get_users, create_user])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}