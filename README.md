# BFV Гомоморфное шифрование тензоров

Rust-приложение для выполнения операций гомоморфного шифрования над векторами и матрицами целых чисел с использованием схемы BFV (Brakerski-Fan-Vercauteren).

## 🔐 Возможности

- **Векторные операции**: сложение, вычитание, умножение (поэлементное), умножение на скаляр
- **Матричные операции**: сложение, поэлементное умножение (Hadamard product), умножение на скаляр
- **Градиентный спуск**: демонстрация обновления параметров модели в зашифрованном виде
- **Безопасность**: все вычисления происходят над зашифрованными данными

## 📦 Структура проекта

```text
bfv_tensor_crypto/
├── Cargo.toml          # Конфигурация и зависимости
└── src/
    ├── lib.rs          # Библиотека с реализацией
    └── main.rs         # Примеры использования
```

## 🚀 Быстрый старт

### Предварительные требования

- Rust 1.73 или новее
- Cargo (обычно устанавливается вместе с Rust)

### Установка Rust

```bash
# Linux/macOS
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Windows
# Скачайте rustup-init.exe с https://rustup.rs/
```

### Сборка

```bash
# Debug сборка (быстрая компиляция)
cargo build

# Release сборка (оптимизированная, рекомендуется)
cargo build --release
```

### Запуск

```bash
# Debug версия
cargo run

# Release версия (быстрее)
cargo run --release
```

### Тесты

```bash
# Запуск всех тестов
cargo test

# Запуск с выводом
cargo test -- --nocapture
```

## 📖 Примеры использования

### Базовый пример: векторные операции

```rust
use bfv_tensor_crypto::{BfvContext, EncryptedVector};

fn main() {
    // Создаём контекст шифрования
    let ctx = BfvContext::new(4096, 1024).unwrap();

    // Исходные векторы
    let a = vec![10, 20, 30];
    let b = vec![5, 10, 15];

    // Шифруем
    let enc_a = EncryptedVector::encrypt(&ctx, &a).unwrap();
    let enc_b = EncryptedVector::encrypt(&ctx, &b).unwrap();

    // Гомоморфное сложение
    let enc_sum = enc_a.add(&enc_b).unwrap();
    let result = enc_sum.decrypt(&ctx).unwrap();

    println!("A + B = {:?}", result); // [15, 30, 45]
}
```

### Матричные операции

```rust
use bfv_tensor_crypto::{BfvContext, EncryptedMatrix};
use ndarray::array;

fn main() {
    let ctx = BfvContext::new(4096, 1024).unwrap();

    let matrix = array![[1, 2, 3], [4, 5, 6]];

    // Шифруем матрицу
    let encrypted = EncryptedMatrix::encrypt(&ctx, &matrix).unwrap();

    // Умножаем на скаляр (гомоморфно)
    let scaled = encrypted.mul_scalar(10, &ctx).unwrap();

    // Расшифровываем
    let result = scaled.decrypt(&ctx).unwrap();

    println!("{}", result);
    // [[10, 20, 30],
    //  [40, 50, 60]]
}
```

### Градиентный спуск (один шаг)

```rust
use bfv_tensor_crypto::{BfvContext, EncryptedVector};

fn main() {
    let ctx = BfvContext::new(4096, 1024).unwrap();

    let theta = vec![100, 200, 300];    // Параметры модели
    let grad = vec![5, 10, 15];          // Градиент
    let learning_rate = 2;                // Скорость обучения

    // Шифруем
    let enc_theta = EncryptedVector::encrypt(&ctx, &theta).unwrap();
    let enc_grad = EncryptedVector::encrypt(&ctx, &grad).unwrap();

    // θ_new = θ - α * ∇ (всё в зашифрованном виде!)
    let enc_alpha_grad = enc_grad.mul_plain(learning_rate, &ctx).unwrap();
    let enc_theta_new = enc_theta.sub(&enc_alpha_grad).unwrap();

    // Расшифровываем результат
    let theta_new = enc_theta_new.decrypt(&ctx).unwrap();

    println!("Обновлённые параметры: {:?}", theta_new);
    // [90, 180, 270]
}
```

## 🔧 API Reference

### BfvContext

Контекст для BFV шифрования с ключами.

```rust
// Создание контекста
let ctx = BfvContext::new(
    poly_degree: usize,        // Рекомендуется: 4096, 8192, 16384
    plaintext_modulus: u64     // Рекомендуется: 1024 для малых чисел
)?;

// Получение ключей
let public_key = ctx.public_key();
let secret_key = ctx.secret_key();
```

### EncryptedVector

Зашифрованный вектор с гомоморфными операциями.

```rust
// Шифрование
let enc = EncryptedVector::encrypt(&ctx, &data)?;

// Расшифровка
let data = enc.decrypt(&ctx)?;

// Операции
let sum = enc_a.add(&enc_b)?;           // A + B
let diff = enc_a.sub(&enc_b)?;          // A - B
let prod = enc_a.mul(&enc_b)?;          // A ⊙ B (поэлементное)
let scaled = enc_a.mul_plain(k, &ctx)?; // A * k
```

### EncryptedMatrix

Зашифрованная матрица (2D тензор).

```rust
use ndarray::Array2;

// Шифрование
let matrix = Array2::from_shape_vec((2, 3), vec![1,2,3,4,5,6])?;
let enc = EncryptedMatrix::encrypt(&ctx, &matrix)?;

// Расшифровка
let matrix = enc.decrypt(&ctx)?;

// Операции
let sum = enc_a.add(&enc_b)?;               // A + B
let hadamard = enc_a.hadamard(&enc_b)?;     // A ⊙ B
let scaled = enc_a.mul_scalar(k, &ctx)?;    // A * k
```

## ⚙️ Параметры безопасности

| Poly Degree | Plaintext Modulus | Уровень безопасности | Производительность |
| ----------- | ----------------- | -------------------- | ------------------ |
| 4096        | 1024              | ~128 бит             | Быстро             |
| 8192        | 4096              | ~192 бит             | Средне             |
| 16384       | 8192              | ~256 бит             | Медленно           |

**Рекомендации**:

- Для тестирования: `poly_degree = 4096`
- Для продакшн: `poly_degree >= 8192`
- Plaintext modulus должен быть меньше ciphertext modulus

## 📚 Дополнительные ресурсы

- **BFV схема**: <https://eprint.iacr.org/2012/144.pdf>
- **Homomorphic Encryption Standardization**: <https://homomorphicencryption.org/>

## 🤝 Использованные библиотеки

- `fhe` - реализация BFV схемы
- `ndarray` - операции с многомерными массивами
- `rand` - генерация случайных чисел для ключей

## ⚠️ Безопасность

**Важно**: Эта реализация предназначена для образовательных и исследовательских целей.
Для продакшн использования требуется:

- Независимый security audit
- Правильный выбор параметров безопасности
- Защита от side-channel атак
- Secure key management

## 📄 Лицензия

MIT License
