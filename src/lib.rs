use fhe::bfv::{
    BfvParameters, BfvParametersBuilder, Ciphertext, Encoding, Plaintext, PublicKey, SecretKey,
};
use fhe_traits::*;
use ndarray::Array2;
use std::sync::Arc;

pub struct BfvContext {
    params: Arc<BfvParameters>,
    secret_key: SecretKey,
    public_key: PublicKey,
}

impl BfvContext {
    pub fn new(poly_degree: usize, plaintext_modulus: u64) -> Result<Self, String> {
        let params = BfvParametersBuilder::new()
            .set_degree(poly_degree)
            .set_plaintext_modulus(plaintext_modulus)
            .set_moduli_sizes(&[45, 45, 45])
            .build_arc()
            .map_err(|e| format!("Ошибка создания параметров: {:?}", e))?;

        let secret_key = SecretKey::random(&params, &mut rand::thread_rng());
        let public_key = PublicKey::new(&secret_key, &mut rand::thread_rng());

        Ok(BfvContext {
            params,
            secret_key,
            public_key,
        })
    }

    pub fn public_key(&self) -> &PublicKey {
        &self.public_key
    }
    pub fn secret_key(&self) -> &SecretKey {
        &self.secret_key
    }
    pub fn params(&self) -> &Arc<BfvParameters> {
        &self.params
    }
}

pub struct EncryptedVector {
    ciphertext: Ciphertext,
    length: usize,
}

impl EncryptedVector {
    pub fn encrypt(ctx: &BfvContext, data: &[i64]) -> Result<Self, String> {
        let data_u64: Vec<u64> = data.iter().map(|&x| x as u64).collect();

        let pt = Plaintext::try_encode(&data_u64, Encoding::poly(), ctx.params())
            .map_err(|e| format!("Ошибка кодирования: {:?}", e))?;

        let ct = ctx
            .public_key()
            .try_encrypt(&pt, &mut rand::thread_rng())
            .map_err(|e| format!("Ошибка шифрования: {:?}", e))?;

        Ok(EncryptedVector {
            ciphertext: ct,
            length: data.len(),
        })
    }

    pub fn decrypt(&self, ctx: &BfvContext) -> Result<Vec<i64>, String> {
        let pt = ctx
            .secret_key()
            .try_decrypt(&self.ciphertext)
            .map_err(|e| format!("Ошибка расшифровки: {:?}", e))?;

        let decoded = Vec::<i64>::try_decode(&pt, Encoding::poly())
            .map_err(|e| format!("Ошибка декодирования: {:?}", e))?;

        Ok(decoded
            .iter()
            .take(self.length)
            .map(|&x| x as i64)
            .collect())
    }

    pub fn add(&self, other: &EncryptedVector) -> Result<Self, String> {
        if self.length != other.length {
            return Err("Векторы должны быть одинаковой длины".to_string());
        }
        Ok(EncryptedVector {
            ciphertext: &self.ciphertext + &other.ciphertext,
            length: self.length,
        })
    }

    pub fn sub(&self, other: &EncryptedVector) -> Result<Self, String> {
        if self.length != other.length {
            return Err("Векторы должны быть одинаковой длины".to_string());
        }
        Ok(EncryptedVector {
            ciphertext: &self.ciphertext - &other.ciphertext,
            length: self.length,
        })
    }

    pub fn mul(&self, other: &EncryptedVector) -> Result<Self, String> {
        if self.length != other.length {
            return Err("Векторы должны быть одинаковой длины".to_string());
        }
        Ok(EncryptedVector {
            ciphertext: &self.ciphertext * &other.ciphertext,
            length: self.length,
        })
    }

    pub fn mul_plain(&self, scalar: i64, ctx: &BfvContext) -> Result<Self, String> {
        let scalar_vec = vec![scalar as u64; self.length];
        let pt = Plaintext::try_encode(&scalar_vec, Encoding::poly(), ctx.params())
            .map_err(|e| format!("Ошибка кодирования: {:?}", e))?;

        Ok(EncryptedVector {
            ciphertext: &self.ciphertext * &pt,
            length: self.length,
        })
    }
}

pub struct EncryptedMatrix {
    rows: Vec<EncryptedVector>,
    rows_count: usize,
    cols_count: usize,
}

impl EncryptedMatrix {
    pub fn encrypt(ctx: &BfvContext, data: &Array2<i64>) -> Result<Self, String> {
        let (rows_count, cols_count) = data.dim();
        let mut rows = Vec::with_capacity(rows_count);

        for i in 0..rows_count {
            let row_data: Vec<i64> = data.row(i).to_vec();
            rows.push(EncryptedVector::encrypt(ctx, &row_data)?);
        }

        Ok(EncryptedMatrix {
            rows,
            rows_count,
            cols_count,
        })
    }

    pub fn decrypt(&self, ctx: &BfvContext) -> Result<Array2<i64>, String> {
        let mut result = Array2::zeros((self.rows_count, self.cols_count));

        for (i, row) in self.rows.iter().enumerate() {
            let decrypted_row = row.decrypt(ctx)?;
            for (j, &val) in decrypted_row.iter().enumerate() {
                result[[i, j]] = val;
            }
        }
        Ok(result)
    }

    pub fn add(&self, other: &EncryptedMatrix) -> Result<Self, String> {
        if self.rows_count != other.rows_count || self.cols_count != other.cols_count {
            return Err("Матрицы должны иметь одинаковые размеры".to_string());
        }

        let mut result_rows = Vec::with_capacity(self.rows_count);
        for i in 0..self.rows_count {
            result_rows.push(self.rows[i].add(&other.rows[i])?);
        }

        Ok(EncryptedMatrix {
            rows: result_rows,
            rows_count: self.rows_count,
            cols_count: self.cols_count,
        })
    }

    pub fn hadamard(&self, other: &EncryptedMatrix) -> Result<Self, String> {
        if self.rows_count != other.rows_count || self.cols_count != other.cols_count {
            return Err("Матрицы должны иметь одинаковые размеры".to_string());
        }

        let mut result_rows = Vec::with_capacity(self.rows_count);
        for i in 0..self.rows_count {
            result_rows.push(self.rows[i].mul(&other.rows[i])?);
        }

        Ok(EncryptedMatrix {
            rows: result_rows,
            rows_count: self.rows_count,
            cols_count: self.cols_count,
        })
    }

    pub fn mul_scalar(&self, scalar: i64, ctx: &BfvContext) -> Result<Self, String> {
        let mut result_rows = Vec::with_capacity(self.rows_count);
        for row in &self.rows {
            result_rows.push(row.mul_plain(scalar, ctx)?);
        }

        Ok(EncryptedMatrix {
            rows: result_rows,
            rows_count: self.rows_count,
            cols_count: self.cols_count,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_encryption() {
        let ctx = BfvContext::new(4096, 1024).unwrap();
        let data = vec![1, 2, 3, 4, 5];

        let encrypted = EncryptedVector::encrypt(&ctx, &data).unwrap();
        let decrypted = encrypted.decrypt(&ctx).unwrap();

        assert_eq!(data, decrypted);
    }

    #[test]
    fn test_vector_addition() {
        let ctx = BfvContext::new(4096, 1024).unwrap();
        let a = vec![10, 20, 30];
        let b = vec![5, 15, 25];

        let enc_a = EncryptedVector::encrypt(&ctx, &a).unwrap();
        let enc_b = EncryptedVector::encrypt(&ctx, &b).unwrap();
        let enc_sum = enc_a.add(&enc_b).unwrap();
        let result = enc_sum.decrypt(&ctx).unwrap();

        assert_eq!(result, vec![15, 35, 55]);
    }
}
