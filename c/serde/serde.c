/*  This code is meant to serve as an example on how to convert any fixed size
    data structure into a stream of bytes with C and save it to a file, or you
    can even send it as data over the internet. This is something that every
    coder should learn.

    The following items are covered in this example:

        1) Serialization of a fixed size struct with multiple fields
        2) Writing that serialized stream into a file
        3) Reading that file and reconstructing the struct from the file
        4) Proving that the data is as expected after reconstruction
*/

/*  Include stardard input and output library. This is needed to create, read,
    write, and delete files. See https://en.cppreference.com/w/c/io.html and
    https://en.cppreference.com/w/c/header/stdio.html for details.
*/
#include <stdio.h>

/*  Define a arbitrary struct that will have multiple fields of fixed size data.
    This structure has a name, date, comment and favourite colour.
*/
struct Person {
    char name[20];      // Person's name field max 19 visible characters
    char date[11];      // Comment publication date max 10 visible characters
    char comment[256];  // Comment about favourite colour
    char favcolour[20]; // The favourite colour
};

int main() {
    // The size of the struct does not change after its fields are modified so
    // we can save the struct size into a variable.
    size_t data_size = sizeof(struct Person);

    // Declare and initialize a variable write_person that is of type
    // `struct Person`.
    struct Person write_person = {
        .name = "Charlie Chad",
        .date = "1.3.2022",
        .comment = "I love the colour magenta so much! It makes me feel so confident!",
        .favcolour = "Magenta"
    };

    // Open a file in read+write+truncate mode and save the file descriptor into
    // variable `file`. "w+" truncates the file, so it will always be empty
    // before anything is written into it.
    FILE *file = fopen("struct.dat", "rw+");

    // It is always good to check for possible errors when handling files, so
    // we check that the return value of `fopen` was not NULL. Exit if so.
    if (file == NULL) {
        return -1;
    }

    // Get the start position of the file. This is needed because the file
    // is not closed until the program has written and read the data in it.
    fpos_t start;
    fgetpos(file, &start);

    // Get a pointer to variable `write_person`. This could be done in the
    // `fwrite` like this: `fwrite(&write_person` but to keep readability,
    // it is done here.
    const void *person_ptr = &write_person;

    // fwrite expects a size of the data and the amount of this data.
    // In this case, there is only one set of Person variables, that has
    // `data_size` size­.
    //
    // This is equal to `fwrite(&write_person, data_size, 1, file);`
    fwrite(person_ptr, data_size, 1, file);

    // Flush the write buffer into the file because the file is not closed in
    // this example. This ensures that the data is there, when it is read in
    // the next steps.
    fflush(file);

    // Set the file pointer to the beginning of the file.
    fsetpos(file, &start);

    // Create a second variable as empty `struct Person`. All of its bytes are
    // set to zero to prove that this works and the contents will indeed change.
    struct Person read_person = {0};

    // In C, it is permitted to directly read bytes to a address the same way
    // it is allowed to directly read raw bytes from a address.
    fread(&read_person, data_size, 1, file);
    
    // Close the file.
    fclose(file);
    
    // Print both person variable fields to the terminal to check if the data is
    // correct.
    printf("Initial person data before write:\n    Name: %s\n    Comment date: %s\n    Comment about colour: %s\n    Favourite colour: %s\n\n", write_person.name, write_person.date, write_person.comment, write_person.favcolour);
    printf("Initial person data after write:\n    Name: %s\n    Comment date: %s\n    Comment about colour: %s\n    Favourite colour: %s\n\n", read_person.name, read_person.date, read_person.comment, read_person.favcolour);

    // Exit returning success value 0
    return 0;
}
