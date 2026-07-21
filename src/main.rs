// Пусть есть логи:
// System(requestid):
// - trace
// - error
// App(requestid):
// - trace
// - error
// - journal (человекочитаемая сводка)

// Есть прототип штуки, которая умеет:
// - парсить логи
// - фильтровать
//  -- по requestid
//  -- по ошибкам
//  -- по изменению счёта (купить/продать)

// Модель данных:
// - Пользователь (userid, имя)
// - Вещи
//  -- Предмет (assetid, название)
//  -- Набор (assetid, количество)
//      comment{-- Собственность (assetid, userid владельца, количество)}
//  -- Таблица предложения (assetid на assetid, userid продавца)
//  -- Таблица спроса (assetid на assetid, userid покупателя)
// - Операция App
//  -- Journal
//   --- Создать пользователя userid с уставным капиталом от 10usd и выше
//   --- Удалить пользователя
//   --- Зарегистрировать assetid с ликвидностью от 50usd
//   --- Удалить assetid (весь asset должен принадлежать пользователю)
//   --- Внести usd для userid (usd (aka доллар сша) - это тип asset)
//   --- Вывести usd для userid
//   --- Купить asset
//   --- Продать asset
//  -- Trace
//   --- Соединить с биржей
//   --- Получить данные с биржи
//   --- Локальная проверка корректности (упреждение ошибок в ответе)
//   --- Отправить запрос в биржу
//   --- Получить ответ от биржи
//  -- Error
//   --- нет asset
//   --- системная ошибка
// - Операция System
//  -- Trace
//   --- Отправить запрос
//   --- Получить ответ
//  -- Error
//   --- нет сети
//   --- отказано в доступе
fn main() {
    if let Err(error) = run() {
        eprintln!("Ошибка: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    println!("Placeholder для экспериментов с cli");

    let parsing_demo =
        r#"[UserBackets{"user_id":"Bob","backets":[Backet{"asset_id":"milk","count":3,},],},]"#;
    let announcements = analysis::parse::just_parse_announcements(parsing_demo)
        .map_err(|_| "не удалось распарсить демонстрационные объявления".to_string())?;
    println!("demo-parsed: {:?}", announcements);

    let filename = match std::env::args().nth(1) {
        Some(name) => name,
        None => {
            eprintln!("Ошибка: Пожалуйста, передайте имя файла как аргумент командной строки.");
            "example.log".to_owned()
        }
    };
    let current_dir = std::env::current_dir()
        .map_err(|error| format!("не удалось получить текущую директорию: {error}"))?;
    println!(
        "Trying opening file '{}' from directory '{}'",
        filename,
        current_dir.to_string_lossy()
    );
    let file = std::fs::File::open(&filename)
        .map_err(|error| format!("не удалось открыть файл '{filename}': {error}"))?;

    let logs = analysis::read_log(file, analysis::READ_MODE_ALL, &[])
        .map_err(|error| format!("не удалось прочитать логи: {error}"))?;
    println!("got logs:");
    logs.iter().for_each(|parsed| println!("  {:?}", parsed));
    Ok(())
}
