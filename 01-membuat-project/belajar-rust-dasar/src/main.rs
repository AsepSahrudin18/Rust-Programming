fn main() {
    println!("Hello, Asep Sahrudin");
}


// membuat function unit test
#[test]
fn hello_word_test() {
    println!("Hello, Asep Sahrudin")
}


// menulis variabel
// variabel di rust bersifat imutable (tidak bisa diubah)
#[test]
fn variabel_coba_ubah_test() {
    let name = "Asep Sahrudin";
    println!("Hello {}", name);
}

// penjelasan terkait mutable di rust
// di rust secara default variabel tidak dapat diubah
// namun jika kita membutuhkan variable yang dapat diubah dapat menggunakan kata kunci let mut
#[test]
fn mutable_test() {
    let mut new_name = "Asep Sahrudin";

    new_name = "Sahrudin aja";
    println!("hello {}", new_name);
}

//  Static Typing
// 1. Rust adalah bahasa yang static typing, artinya ketika kita membuat variabel dengan jenis data tertentu, maka dia tidak akan berubah menjadi tipe data lainnya 
// 2. Sebelumnya kita telah membuat data variabel dengan text/string, kita tidak bisa mengubah variabel tersebut dengan data angka/numeric contohnya.
#[test]
fn static_typing_test() {
    let new_name = "Asep Sahrudin";

    // new_name = 10; // ini akan error
    println!("hello {}", new_name);
}

// #### Shadowing
// 1. di rust kita bisa membuat variabel dengan nama yang sama
// 2. Namun saat membuat variabel dengan nama yang sama, variabel yang sebelumnya akan tertutup atau disebut shadowing
// 3. praktik ini mungkin kurang baik jika dilakukan terlalu sering, karena bisa membingungkan yang membaca kode kita.
// 4. namun ini diperbolehkan di rust.

#[test]
fn shadowing_test() {
    let new_name = "Asep Sahrudin";
    println!("hello {}", new_name);

    let new_name = "Rinni";
    println!("{}",new_name);
}