# Concepts

## COM: Component Object Model
The Component Object Model (COM) is a binary standard created by Microsoft that lets software components—written in different languages or compiled at different times—talk to one another without sharing source code or internal memory layouts.
Instead of exposing raw classes or C++ structs directly across a boundary, COM exposes interfaces with a fixed memory layout (a table of function pointers, known as a vtable). Because the layout is standardized at the binary level, Rust code can call a COM object written in C++ just like calling any function pointer.
