use bfv_tensor_crypto::{BfvContext, EncryptedMatrix, EncryptedVector};
use ndarray::array;

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   BFV Гомоморфное шифрование тензоров и векторов     ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    // Создаём контекст с параметрами безопасности
    println!("Инициализация BFV контекста...");
    let ctx = BfvContext::new(4096, 1024).expect("Не удалось создать BFV контекст");

    println!("✓ Контекст создан");
    println!("  • Степень полинома: 4096");
    println!("  • Модуль plaintext: 1024\n");

    // ═══════════════════════════════════════════════════════
    // ПРИМЕР 1: Операции с векторами
    // ═══════════════════════════════════════════════════════
    println!("┌─────────────────────────────────────────┐");
    println!("│ Пример 1: Векторные операции            │");
    println!("└─────────────────────────────────────────┘");

    let vec_a = vec![10, 20, 30, 40, 50];
    let vec_b = vec![5, 10, 15, 20, 25];

    println!("\nВектор A: {:?}", vec_a);
    println!("Вектор B: {:?}", vec_b);

    // Шифрование
    println!("\n→ Шифрование векторов...");
    let enc_a = EncryptedVector::encrypt(&ctx, &vec_a).expect("Ошибка шифрования A");
    let enc_b = EncryptedVector::encrypt(&ctx, &vec_b).expect("Ошибка шифрования B");
    println!("✓ Векторы зашифрованы\n");

    // Гомоморфное сложение
    println!("→ Гомоморфное сложение: A + B");
    let enc_sum = enc_a.add(&enc_b).expect("Ошибка сложения");
    let sum = enc_sum.decrypt(&ctx).expect("Ошибка расшифровки");
    println!("  Результат: {:?}\n", sum);

    // Гомоморфное умножение
    println!("→ Гомоморфное умножение: A * B");
    let enc_product = enc_a.mul(&enc_b).expect("Ошибка умножения");
    let product = enc_product.decrypt(&ctx).expect("Ошибка расшифровки");
    println!("  Результат: {:?}\n", product);

    // Умножение на скаляр
    println!("→ Умножение на скаляр: A * 3");
    let enc_scaled = enc_a
        .mul_plain(3, &ctx)
        .expect("Ошибка умножения на скаляр");
    let scaled = enc_scaled.decrypt(&ctx).expect("Ошибка расшифровки");
    println!("  Результат: {:?}\n", scaled);

    // Вычитание
    println!("→ Гомоморфное вычитание: A - B");
    let enc_diff = enc_a.sub(&enc_b).expect("Ошибка вычитания");
    let diff = enc_diff.decrypt(&ctx).expect("Ошибка расшифровки");
    println!("  Результат: {:?}\n", diff);

    // ═══════════════════════════════════════════════════════
    // ПРИМЕР 2: Операции с матрицами
    // ═══════════════════════════════════════════════════════
    println!("┌─────────────────────────────────────────┐");
    println!("│ Пример 2: Матричные операции            │");
    println!("└─────────────────────────────────────────┘");

    let matrix_a = array![[1, 2, 3], [4, 5, 6]];

    let matrix_b = array![[10, 20, 30], [40, 50, 60]];

    println!("\nМатрица A:");
    println!("{}", matrix_a);
    println!("\nМатрица B:");
    println!("{}", matrix_b);

    // Шифрование
    println!("\n→ Шифрование матриц...");
    let enc_mat_a = EncryptedMatrix::encrypt(&ctx, &matrix_a).expect("Ошибка шифрования матрицы A");
    let enc_mat_b = EncryptedMatrix::encrypt(&ctx, &matrix_b).expect("Ошибка шифрования матрицы B");
    println!("✓ Матрицы зашифрованы\n");

    // Сложение
    println!("→ Гомоморфное сложение: A + B");
    let enc_mat_sum = enc_mat_a.add(&enc_mat_b).expect("Ошибка сложения матриц");
    let mat_sum = enc_mat_sum.decrypt(&ctx).expect("Ошибка расшифровки");
    println!("{}", mat_sum);

    // Поэлементное умножение (Hadamard)
    println!("\n→ Поэлементное умножение (Hadamard): A ⊙ B");
    let enc_mat_hadamard = enc_mat_a
        .hadamard(&enc_mat_b)
        .expect("Ошибка поэлементного умножения");
    let mat_hadamard = enc_mat_hadamard.decrypt(&ctx).expect("Ошибка расшифровки");
    println!("{}", mat_hadamard);

    // Умножение на скаляр
    println!("\n→ Умножение на скаляр: A * 5");
    let enc_mat_scaled = enc_mat_a
        .mul_scalar(5, &ctx)
        .expect("Ошибка умножения на скаляр");
    let mat_scaled = enc_mat_scaled.decrypt(&ctx).expect("Ошибка расшифровки");
    println!("{}", mat_scaled);

    // ═══════════════════════════════════════════════════════
    // ПРИМЕР 3: Вычисление градиентного шага (демонстрация)
    // ═══════════════════════════════════════════════════════
    println!("\n┌─────────────────────────────────────────┐");
    println!("│ Пример 3: Градиентный спуск (шаг)       │");
    println!("└─────────────────────────────────────────┘");

    let theta = vec![100, 80, 60]; // Параметры модели
    let grad = vec![5, 10, 15]; // Градиент
    let learning_rate = 2; // Скорость обучения

    println!("\nПараметры θ: {:?}", theta);
    println!("Градиент ∇: {:?}", grad);
    println!("Learning rate α: {}", learning_rate);

    // Шифруем
    let enc_theta = EncryptedVector::encrypt(&ctx, &theta).unwrap();
    let enc_grad = EncryptedVector::encrypt(&ctx, &grad).unwrap();

    // Гомоморфное вычисление: θ_new = θ - α * ∇
    let enc_scaled_grad = enc_grad.mul_plain(learning_rate, &ctx).unwrap();
    let enc_theta_new = enc_theta.sub(&enc_scaled_grad).unwrap();

    let theta_new = enc_theta_new.decrypt(&ctx).unwrap();

    println!("\n→ Обновление: θ_new = θ - α·∇");
    println!("  Результат: {:?}", theta_new);
    println!("  Ожидаемо: {:?}\n", vec![90, 60, 30]);

    println!("╔══════════════════════════════════════════════════════╗");
    println!("║         Все операции выполнены успешно! ✓            ║");
    println!("╚══════════════════════════════════════════════════════╝");
}
