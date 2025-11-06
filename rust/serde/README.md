This code is meant to serve as an example on how to convert any fixed size data structure into a stream of bytes with Rust and save it to a file, or you can even send it as data over the internet. This is something that every coder should learn.

The following items are covered in this example:

    1. Serialization of a fixed size struct with multiple fields

    2. Writing that serialized stream into a file

    3. Reading that file and reconstructing the struct from the file

    4. Proving that the data is as expected after reconstruction

Unlike C, Rust does not make type conversions easy. However, it does allow it. In this example the struct is identical to the [C version](https://github.com/rronkkeli/educationals/tree/master/c/serde) in this repository and if you want to, you should be able to verify that the files created by both versions are equal. The struct is cast as a raw byte pointer, which is unsafe. It is unsafe even with C, but the difference is, that C does not care.

Feel free to copy the code and experiment on data structures of your own. Remember that if there are any pointers in those struct fields, you will have problems if you do not handle that data differently.