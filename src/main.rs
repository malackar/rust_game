use macroquad::prelude::*;

// Константы для настройки игрового окна и объектов
const WINDOW_WIDTH: f32 = 1024.0;   // Ширина окна игры
const WINDOW_HEIGHT: f32 = 768.0;   // Высота окна игры
const CUBE_SIZE: f32 = 32.0;        // Размер игрока (кубика)
const CUBE_SPEED: f32 = 200.0;      // Скорость перемещения кубика (пикселей в секунду)
const WALL_THICKNESS: f32 = 4.0;    // Толщина стен лабиринта
const CELL_SIZE: f32 = 80.0;        // Размер ячейки сетки для генерации лабиринта
const COIN_SIZE: f32 = 15.0;        // Размер монетки
const COIN_COUNT: usize = 15;       // Количество монеток (не используется, но может быть полезно)

/// Структура, представляющая стену лабиринта
#[derive(Clone, Copy)]
struct Wall {
    x: f32,  // Позиция по оси X
    y: f32,  // Позиция по оси Y
    w: f32,  // Ширина стены
    h: f32,  // Высота стены
}

/// Структура, представляющая монетку для сбора
#[derive(Clone, Copy)]
struct Coin {
    x: f32,           // Позиция по оси X
    y: f32,           // Позиция по оси Y
    collected: bool,  // Флаг: собрана ли монетка
}

/// Проверяет пересечение двух прямоугольников
/// Возвращает true, если прямоугольники пересекаются
fn rects_overlap(x1: f32, y1: f32, w1: f32, h1: f32, x2: f32, y2: f32, w2: f32, h2: f32) -> bool {
    x1 < x2 + w2 && x1 + w1 > x2 && y1 < y2 + h2 && y1 + h1 > y2
}

/// Генерирует лабиринт из стен
/// Возвращает вектор стен, образующих лабиринт
fn generate_maze() -> Vec<Wall> {
    let mut walls = Vec::new();

    // Вычисляем количество колонок и строк сетки
    let cols = (WINDOW_WIDTH / CELL_SIZE) as i32;
    let rows = (WINDOW_HEIGHT / CELL_SIZE) as i32;

    // Создаём внешние границы (стены по периметру окна)
    // Верхняя граница
    walls.push(Wall { x: 0.0, y: 0.0, w: WINDOW_WIDTH, h: WALL_THICKNESS });
    // Нижняя граница
    walls.push(Wall { x: 0.0, y: WINDOW_HEIGHT - WALL_THICKNESS, w: WINDOW_WIDTH, h: WALL_THICKNESS });
    // Левая граница
    walls.push(Wall { x: 0.0, y: 0.0, w: WALL_THICKNESS, h: WINDOW_HEIGHT });
    // Правая граница
    walls.push(Wall { x: WINDOW_WIDTH - WALL_THICKNESS, y: 0.0, w: WALL_THICKNESS, h: WINDOW_HEIGHT });

    // Генерируем внутренние стены на основе сетки
    for row in 1..rows {
        for col in 1..cols {
            let x = col as f32 * CELL_SIZE;
            let y = row as f32 * CELL_SIZE;

            // Вертикальная стена: добавляется, если (row + col) не кратно 3
            if (row + col) % 3 != 0 {
                walls.push(Wall {
                    x: x - WALL_THICKNESS / 2.0,
                    y: y - CELL_SIZE / 2.0,
                    w: WALL_THICKNESS,
                    h: CELL_SIZE,
                });
            }

            // Горизонтальная стена: добавляется, если (row + col) не даёт остаток 1 при делении на 3
            if (row + col) % 3 != 1 {
                walls.push(Wall {
                    x: x - CELL_SIZE / 2.0,
                    y: y - WALL_THICKNESS / 2.0,
                    w: CELL_SIZE,
                    h: WALL_THICKNESS,
                });
            }
        }
    }

    walls
}

/// Генерирует монетки в позициях лабиринта
/// walls - срез стен лабиринта (не используется, но может быть полезен для проверки позиций)
/// Возвращает вектор монеток
fn generate_coins(walls: &[Wall]) -> Vec<Coin> {
    let mut coins = Vec::new();

    // Позиции для монеток (распределяем по ячейкам лабиринта)
    // Каждая пара (col, row) указывает на ячейку сетки
    let positions = [
        (2, 1), (4, 2), (6, 1), (8, 3), (10, 2),
        (3, 4), (5, 5), (7, 4), (9, 6), (11, 5),
        (2, 7), (6, 8), (8, 7), (10, 8), (4, 6),
    ];

    // Создаём монетки в указанных позициях
    for (col, row) in positions.iter() {
        let x = *col as f32 * CELL_SIZE - CELL_SIZE / 2.0;
        let y = *row as f32 * CELL_SIZE - CELL_SIZE / 2.0;
        coins.push(Coin { x, y, collected: false });
    }

    coins
}

/// Конфигурация окна игры
fn window_conf() -> Conf {
    Conf {
        window_title: "Кубик".to_string(),
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        ..Default::default()
    }
}

/// Главная функция игры с использованием макроса macroquad
#[macroquad::main(window_conf)]
async fn main() {
    // Начальная позиция кубика
    let mut cube_x = 100.0;
    let mut cube_y = 100.0;
    
    // Генерируем лабиринт и монетки
    let walls = generate_maze();
    let mut coins = generate_coins(&walls);
    let mut score = 0;  // Счётчик собранных монеток

    // Основной игровой цикл
    loop {
        // Получаем время между кадрами (delta time) для плавного движения
        let dt = get_frame_time();

        // Вычисляем следующую позицию кубика
        let mut next_x = cube_x;
        let mut next_y = cube_y;

        // Обработка нажатий клавиш для перемещения
        if is_key_down(KeyCode::Left) {
            next_x -= CUBE_SPEED * dt;
        }
        if is_key_down(KeyCode::Right) {
            next_x += CUBE_SPEED * dt;
        }
        if is_key_down(KeyCode::Up) {
            next_y -= CUBE_SPEED * dt;
        }
        if is_key_down(KeyCode::Down) {
            next_y += CUBE_SPEED * dt;
        }

        // Ограничение в пределах окна
        next_x = next_x.clamp(0.0, WINDOW_WIDTH - CUBE_SIZE);
        next_y = next_y.clamp(0.0, WINDOW_HEIGHT - CUBE_SIZE);

        // Проверка коллизий со стенами
        let mut collided = false;
        for wall in &walls {
            if rects_overlap(next_x, next_y, CUBE_SIZE, CUBE_SIZE, wall.x, wall.y, wall.w, wall.h) {
                collided = true;
                break;
            }
        }

        // Если столкновений нет, обновляем позицию кубика
        if !collided {
            cube_x = next_x;
            cube_y = next_y;
        }

        // Проверка сбора монеток
        for coin in &mut coins {
            if !coin.collected {
                if rects_overlap(cube_x, cube_y, CUBE_SIZE, CUBE_SIZE, coin.x, coin.y, COIN_SIZE, COIN_SIZE) {
                    coin.collected = true;
                    score += 1;
                }
            }
        }

        // Очищаем экран чёрным цветом
        clear_background(BLACK);

        // Рисуем стены лабиринта синим цветом
        for wall in &walls {
            draw_rectangle(wall.x, wall.y, wall.w, wall.h, BLUE);
        }

        // Рисуем монетки жёлтым цветом (только несобранные)
        for coin in &coins {
            if !coin.collected {
                draw_circle(coin.x + COIN_SIZE / 2.0, coin.y + COIN_SIZE / 2.0, COIN_SIZE / 2.0, YELLOW);
            }
        }

        // Рисуем кубик (игрока) красным цветом
        draw_rectangle(cube_x, cube_y, CUBE_SIZE, CUBE_SIZE, RED);

        // Рисуем рамку со счётом (левый верхний угол, 40x90)
        let score_x = 10.0;
        let score_y = 10.0;
        draw_rectangle(score_x, score_y, 120.0, 40.0, DARKGRAY);
        draw_rectangle_lines(score_x, score_y, 120.0, 40.0, 2.0, WHITE);

        // Отображаем текст счёта
        let score_text = format!("Score: {}", score);
        draw_text(score_text.as_str(), score_x + 5.0, score_y + 28.0, 24.0, WHITE);

        // Ждём следующего кадра
        next_frame().await;
    }
}
