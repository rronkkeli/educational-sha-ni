This code is meant to serve as an example on how to convert any fixed size data structure into a stream of bytes with C and save it to a file, or you can even send it as data over the internet. This is something that every coder should learn.

The following items are covered in this example:

    1. Serialization of a fixed size struct with multiple fields

    2. Writing that serialized stream into a file

    3. Reading that file and reconstructing the struct from the file

    4. Proving that the data is as expected after reconstruction

C allows converting types pretty easily and it is the programmer's responsibility to check that the size and structures match. The example shows you how to cast a struct as raw bytes and raw bytes back to a struct. If you want to check out, there is now a [Rust version](https://github.com/rronkkeli/educationals/tree/master/rust/serde) of this same functionality.

Feel free to copy the code and experiment on data structures of your own. Remember that if there are any pointers in those struct fields, you will have problems if you do not handle that data differently.