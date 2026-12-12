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

#### Penjelasan terkait Mutable
1. Seperti yang sudah dijelaskan sebelumnya variabel yang sudah diisi tidak bisa diubah atau disebut immutable
2. Namun rust juga memperbolehkan jika ingin membuat variable yang dapat diubah atau disebut mutable
3. caranya kita bisa gunakan kata kunci let mut

```
let mut
```

#### Static Typing
1. Rust adalah bahasa yang static typing, artinya ketika kita membuat variabel dengan jenis data tertentu, maka dia tidak akan berubah menjadi tipe data lainnya 
2. Sebelumnya kita telah membuat data variabel dengan text/string, kita tidak bisa mengubah variabel tersebut dengan data angka/numeric contohnya.


#### Shadowing
1. di rust kita bisa membuat variabel dengan nama yang sama
2. Namun saat membuat variabel dengan nama yang sama, variabel yang sebelumnya akan tertutup atau disebut shadowing
3. praktik ini mungkin kurang baik jika dilakukan terlalu sering, karena bisa membingungkan yang membaca kode kita.
4. namun ini diperbolehkan di rust.


```
#[test]
fn shadowing_test() {
    let new_name = "Asep Sahrudin";
    println!("hello {}", new_name);

    let new_name = "Rinni"; // ini disebut shadowing 
    println!("{}",new_name);
}
```