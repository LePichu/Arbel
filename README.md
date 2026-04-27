# Arbel
> **HIGHLY Experimental** **_VHDL_** *Lowering/Transpilation* tool inspired by **Babel** and operating on *hopes and dreams and existential slopping*.

## Lore
> **_"I sent you my paws pls respond_"**
> <img width="158" height="156" alt="image" src="https://github.com/user-attachments/assets/6bf94d27-da8e-45cd-9299-fcbe6d40225e" />
> ~ Me, 2025, to VHDL after looking at it

This is my *love letter* 💛 to the HDL Ecosystem *as a whole*, **VHDL-2019** got **CUCKED** like 67 times in terms of platform support and I have decided to pull it out of the Cuck Chair of Agartha myself, *hopefully* it works. 

At the present, I am slopping the following into existence:
| Feature | Priority | Notes |
|---|---|---|
| Conditional analysis (`--?if`) | **P0** | Lexer-level preprocessor pass, no grammar changes needed |
| Mode views / interfaces | **P0** | Covers AXI/AHB bus patterns; the core use-case |
| Enhanced generic packages | P1 | Partially back-mappable to VHDL-2008 constructs |
| Enumeration attributes | P1 | Can be wrapped via helper functions |
| Partially connected ports | P2 | Expanded to explicit `open` port assignments |

## Usage
I do **NOT** expect anyone to be using this right now, but if you are *the unfortunate soul* who has decided to pick this up, oh well, here are a few examples:

```sh
arbel --std 2008 src/my_design.vhd
```

```sh
arbel --std 2008 --define TOOL=ghdl --define SIM=1 src/my_design.vhd
```

This is *assuming you ran* `cargo install --path .` before, or just replace `arbel` with `cargo run --` in those snippets.

## Contributing
Please do **NOT** contribute to this, *I am slopping it, I am slopping it so good*. 

## License
As always, [MIT License](./LICENSE); because I am *too lazy* to pick another one **AND** because MIT has insane rizz points. 
