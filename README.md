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
