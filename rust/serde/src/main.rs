// Include file system and input/output libraries.
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

// In order to ensure the compatibility with other compilations of programs
// from the same code on different architectures, it is a good practice to use
// C representation of structs.
#[repr(C)]
struct Person {
    name: [u8; 20],      // Person's name field max 19 visible characters
    date: [u8; 11],      // Comment publication date max 10 visible characters
    comment: [u8; 256],  // Comment about favourite colour
    favcolour: [u8; 20], // The favourite colour
}

fn main() -> std::io::Result<()> {
    // Create a variable of type Person and initialize its values to zero.
    let mut write_person: Person = unsafe { std::mem::zeroed() };

    // Update the fields. This is done like this because unlike C, Rust does not
    // zero struct field padding. This is why the struct variable was zeroed
    // before assigning any values into its fields.
    write_person.name[..12].clone_from_slice(b"Charlie Chad");
    write_person.date[..8].clone_from_slice(b"1.3.2022");
    write_person.comment[..65].clone_from_slice(b"I love the colour magenta so much! It makes me feel so confident!");
    write_person.favcolour[..7].clone_from_slice(b"Magenta");


    // Open the file in write, create, truncate, and read modes.
    let mut file: File = File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .read(true)
        .open("struct.dat")?;


    // Convert the pointer of variable `write_person` to raw pointer to bytes.
    // `&mut write_person` gets the pointer to the variable contents.
    // `&mut write_person as *mut Person` casts that pointer into a raw pointer
    // type. This is an intermediate pointer that is cast into raw pointer to
    // bytes with `*mut Person as *mut u8`.
    let data_ptr: *mut u8 = &mut write_person as *mut Person as *mut u8;

    // Get the size of struct Person in bytes.
    let size: usize = std::mem::size_of::<Person>();
 
    // Finally re-interpret the write_person variable contents as byte slice.
    let raw_bytes: &mut [u8] = unsafe {
        std::slice::from_raw_parts_mut(data_ptr, size)
    };

    // Write the data into the opened file and flush the buffer so the data is
    // available when we read it in the next step.
    file.write(raw_bytes)?;
    file.flush()?;

    // Move the file pointer to te beginning of the file.
    file.seek(SeekFrom::Start(0))?;

    // Declare an empty Person variable and a read buffer for data bytes.
    let mut read_person: Person = unsafe { std::mem::zeroed() };
    // Same as before, the pointer to a Person struct is cast to a raw pointer
    // to bytes.
    let read_buf_ptr: &mut [u8] = unsafe {
        std::slice::from_raw_parts_mut(
            &mut read_person as *mut Person as *mut u8, size
        )
    };

    // Read the file contents into the buffer.
    file.read(read_buf_ptr)?;

    // Because the read buffer points to exactly same memory address, the read
    // command actually already did fill the struct data for us. We can now
    // print the fields to the terminal to check the values.
    println!("Initial person data before write:\n    Name: {}\n    Comment date: {}\n    Comment about colour: {}\n    Favourite colour: {}\n\n",
        str::from_utf8(&write_person.name).unwrap(),
        str::from_utf8(&write_person.date).unwrap(),
        str::from_utf8(&write_person.comment).unwrap(),
        str::from_utf8(&write_person.favcolour).unwrap());

    println!("Initial person data after write:\n    Name: {}\n    Comment date: {}\n    Comment about colour: {}\n    Favourite colour: {}\n\n",
        str::from_utf8(&read_person.name).unwrap(),
        str::from_utf8(&read_person.date).unwrap(),
        str::from_utf8(&read_person.comment).unwrap(),
        str::from_utf8(&read_person.favcolour).unwrap());

    // Return ok value
    Ok(())
}
