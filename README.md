# rust-crypter 

Crypter written in pure rust.

## How to use 
> Not implemented yet

```
./crypter --pack myfile.exe --output mycryptedfile.exe
```

## Purpose 
The first main objective is to write a calssical crypter in pure rust: 
- encryption of the payload
- creation of the stub
- combination of both of them in the final exe.
```
Exe:
*--------------------------------*
| *----------------------------* |
| |            Stub            | |
| *----------------------------* |
| *----------------------------* |
| |                            | |
| |                            | |  
| |     Encrypted Paypload     | |
| |                            | |
| |                            | |
| *----------------------------* |
*--------------------------------*
```


The second objective is to add a different way of representing/store the encrypted payload in the final exe: 
hide the encrypted payload using steganography with different approach :
- use a legitimate binary and store a map (position, size) of encrypted slice of th payload in the legitimate payload
- hide the encrypted payload in a hidden resource file
- ...

## How it works

- `crypto.rs` is responsible of the cryptographic functions. The payload is encrypted using AES128-GCM from RustCrypto
- `protection.rs` produces a `u8` vector containing the encrypted payload bytes.
- `stub.rs` contains the loader that will decrypts and executes the payload.
- `builder.rs` is a tiny script that procuces the final exe.  _Not implemented yet._
