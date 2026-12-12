# Membuat Project

- Untuk membuat project bisa gunakan perintah:
```
cargo new nama-project
```
- Nanti akan dibuatkan sebuah folder sesuai dengan nama projectnya


#### Menjalankan Unit Test
cara membuat function unit test di Rust

```
#[test]
fn nama_unit_test() {
    println!("hello world");
}
```

untuk menjalankan unit test secara spesifik

```
cargo test nama_test_function -- --exact
```

kalau mau sekaligus semua unit test cukup dengan perintah

```
cargo test
```

#### Membuat Variable
1. Variabel adalah tempat untuk menyimpan data
2. Cara membuat variabel di rust bisa menggunakan kata kunci let
3. Setelah variabel diisi data, maka tidak bisa variabel tersebut diubah lagi.
