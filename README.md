#### nibble_script_optimized_char_encoding

# Nibble Script Rust Module


## nibble_script_optimized_char_encoding  -> An Annoying Script!

Mostly-read-able-ish but highly irritating character sets that are a subset of ASCII, for compressing text to two characters per byte, possibly useful as a way to study/teach such topics as:
- character encoding
- vowel-frequency analysis
- optimization

You might claim that Nibble babble boggles, and you nnight'ba'right.


# Character-Set Size

u8 or 0-255 allows for up to 256 options, though only ~128 are used for ASCII.

Moving down from 256 to 128 gives you half as much ability, but for the same cost as 8-bit because 'bytes' are the unit of computation.

If someone offered you half as much dinner for the same price...would you think that sounded like a good idea? (You like throwing your resources away? Hmmm...)

Moving down from 8 bits to 7 or 6 or 5 bits is even less 'dinner' for the same price: the 8bit byte is the unit (for better or worse).

But what if we could make a nibble-sized (4-bit) character-set? Then you would get two dinners for the price of one, instead of half a dinner for the price of one. How does that sound? (So, you want more resource efficiency and effectiveness...? Yes, you should!)

A nibble or 4-bit is 0-15. 'Roman' characters are 26...without numbers.

0-15 means there can only be 16 characters in a nibble-script.

There are (currently) two nibble-script encoding options mapped out, one focused on mostly-readable letters, the other focused on allowing for numbers.
- alpha_nibble_encoding
- alphanumeric_nibble_script_encoding

## nibble script 1: alpha_nibblescript_encoding: no-numbers
```
e     -> a
o,u   -> v
w     -> vv
j,y   -> i
z,s   -> f
q     -> c
m     -> nn
x     -> k
' for all non-letters
no numbers
all lower case
```
nibble_script tally: 27 - 11 = 16, OK! 

## Steps for type-1 nibble-script (no number)
Step 1: all lower case
Step 2: convert each single numerals to word+space so "303" becomes -> "three zero three"
Step 3: replace all non-alphabetic characters with '
Step 4: letter-compress with above rules



## Alpha-Numeric Nibble-Script 2: alphanumeric_nibble_script_encoding
More useful if you need to convey numbers, but likely even less easily readable.


nibble_script2...use all 0-9 numbers by subbing some letters to numbers.
step 1: all lower case
step 2: ' for all alpha-numeric 
step 3: letter-compression step

e     -> a
o,u   -> v
w     -> vv
j,y   -> i
z,s   -> f
q     -> c
m     -> nn
x     -> k
' for all non-letters

step 4: number compression step

d -> 0
p -> 9
b -> 8
l -> 7
g -> 6
f -> 5
a -> 4
k -> 3
t -> 2
i -> 1

## Combined/Hybrid Use
- A micro-controller or a research station device might selectively make user of number-logs (e.g. bird sighting counts) using number-retaining nibbles. And ~readable text logs can be stored in the other encoding. 

### Notes & Challenges:
As an experiment this may be self-defeatingly going in opposite directions: vowel-obscuring, or read-able. If your only goal is readability, how would you design a 16-char symbol set? 

This is in no way a form of cryptographic encryption: It is simply readable! (almost...) But this may be useful:
A. As a teaching tool to explore language and how UTF-8/ASCII work, with lots of low hanging fruit branch-off project ideas.
B. As a tool (perhaps with good compression as well) for embedded devices, remote research sites, possibly outer-space, where network efficiency and memory-efficiency are critically important.
C. As one of many possible language processing layers in a larger pipeline.


# Scope:

- Should work on any plain-text file.
(there is a strict or loose way to do this, I prefer loose:

Plan A: Do not rely upon file extensions, try to process the input file.

instead of making a long list of accepted file extensions and edge case no-extension-files
just try to read the file bytes and find utf-8 characters, if no characters, nothing to do 'empty file',
if there are characters, convert them.
if there are some characters and other non-characters or broken bytes, so be it. iterate byte by byte looking for first-byte-of-UTF-8 characters (which may be a single byte).

likewise if directed at a '.nibbletxt' file, try to process it as nibble-script. if it errors-out, so be it. 
As long as the file has an even-byte-number of bits (e.g. not total 3bits), it should be 'readable' as nibble-script (if not fun to read). 

)


- nibbletxt (u4) to plaintext (u8) is two way conversion.
- nibble-script is one-way compression: no systematic way to decompress (or not fully).

E.g. the transformed result "hallv'" from "Hello!" cannot be perfectly reversed to the original input. But, for anyone used to reading first-folio-shakespeare, type-font (v for u, w, v), vowels (ever changing), and f-s substitution are easily adaptable. For common-words it actually should be possible to do a log of two-way conversion, but not in all cases. 'did ja vvak tha dvg todai?'

absolute path
terse production-error messages, 
no heap (beware of Rust macros that use heap: no heap allowed here, zero heap)
maybe buffy format if needed,

plaintext file reading is by character, not byte (or by byte with checking):
iterate character by character, any non-ascii character or multibyte char becomes '

- No-Load: use byte bucket-brigade to process file data. use small buffers 64bytes or less.


- No-Heap Formatting
buffy-module may not be needed as only ascii are ever shown to terminal,
but bucket-brigade file processing (file to file, file to tui) should be used.

# Functions:
- .nibbletxt file contents shown in terminal
- plaintext to nibble-script shown in terminal
- plaintext to .nibbletxt written to file
- plaintext to nibble-script plaintext utf-8 file
- dir of plaintext files to dir of .nibbletxt files (not recursive)
- dir of .nibbletxt files to dir of plaintext files (not recursive)



note:
nibble_script could be shown as all upper or all lower case for letters... 

e.g. 
read_nibble_script_to_terminal( // (print to terminal)
nibbletxt_path,
lower_case: bool,
alphanumeric_nibble_script_encoding_mode: bool,
): result<>

txt_file_to_nibble_script_to_terminal( // (print to terminal)
plaintxtfile_input_path,
lower_case: bool,
alphanumeric_nibble_script_encoding_mode: bool,
): result<>


nibbletxt_to_nibble_script_utf8txt_file( // (makes .txt file)
nibbletxt_path,
lower_case: bool,
alphanumeric_nibble_script_encoding_mode: bool
): result<path,err>


nibbletxts_dir_to_utf8txt_nibble_script_file_txtfiles_dir( // (makes .txt files)
nibbletxt_path_dir
lower_case: bool,
alphanumeric_nibble_script_encoding_mode: bool
): result<path,err>


txt_file_to_nibbletxt_file( // no lower-case option
plaintxtfile_input_path: plain file path_string
alphanumeric_nibble_script_encoding_mode: bool
): result<path,err>

txt_files_dir_to_nibbletxt_files_dir( // (not recursive)
dir_input_path: dir path_string
alphanumeric_nibble_script_encoding_mode: bool
): result<path,err>

txt_file_to_utf8_nibblescript_file( // no lower-case option
plaintxtfile_input_path: plain file path_string
lower_case: bool,
alphanumeric_nibble_script_encoding_mode: bool
): result<path,err>

txt_files_dir_to_utf8_nibblescript_files_dir( // (not recursive)
dir_input_path: dir path_string
lower_case: bool,
alphanumeric_nibble_script_encoding_mode: bool
): result<path,err>

# Error Enum/Struct/Impl for terse and other errors:
- no_read_file or "err cannot read file"
- no_write_file or "err cannot write file"
- not_file "err not file"
- not_dir "err not dir"
- other exception: other_error


# Handling:
following "production-Rust rules"
- if a case/exception/'error' is recoverable: create an error log file in CWD, with each issue on a line. 
e.g. nibble_error_log.txt (appended)
e.g. one bad file, one bad byte, one-off error-return from helper-function due to radiation-bit-flip or hardware-failure, etc.
- if the function can do nothing except return an error because, e.g. it was not given a valid path (or any path) to process, then there should be a terse error return, e.g. 'err no path' or 'missing arg' or if the argument is wrong 'not file'
- even a 'readable file' that contains zero characters, or only one character, is not technically an error, there was just nothing to do. Like asking to process a blank file; not a malfunction-error or bad-input, just nothing to do. In these cases, don't invent 'error-ness', just process the file. 

This is in CWD, there is only one input file-name in CWD.
For generated Output: if collision found, number-increment file name until new file-name is found
original/collision dogs.txt -> 1_dogs.txt -> 2_dogs.txt etc.


# Design

Since Rust (probably) does not yet support nibble operations,
There is perhaps a question of whether (or where) to try to load and handle one byte as two letters. Can a file have bits written, or only bytes?




probably 'bytes' is (sadly) the required unit of operations.

Padding: So often there will be an empty ' character at the end of a byte.

Each u8 byte contains two 4-bit nibbles
High nibble (bits 7-4) = character 1
Low nibble (bits 3-0) = character 2

encoding 1: alpha_nibblescript_encoding

Hex/bit -> lowercase -> uppercase

0 -> d -> D
1 -> i -> I
2 -> t -> T
3 -> k -> K
4 -> a -> A
5 -> f -> F
6 -> g -> G
7 -> l -> L
8 -> b -> B
9 -> p -> P

10 A	-> n	-> N
11 B	-> r	-> R
12 C	-> c	-> C
13 D	-> v	-> V
14 E	-> h	-> H
15 F	-> '	-> '

encoding 2: alphanumeric_nibble_script_encoding

Hex/bit == lowercase == uppercase

0	
1	
2	
3	
4	
5	
6	
7	
8	
9	

Hex/bit -> lowercase -> uppercase

10 A	-> n	-> N
11 B	-> r	-> R
12 C	-> c	-> C
13 D	-> v	-> V
14 E	-> h	-> H
15 F	-> '	-> '

### Example:
utf-8: hex: 61 -> "a"
nibls: hex: 61 -> "61", or "gi" or "GI" 


// ///////////////////////////////////////////
// ///////////////////////////////////////////

(production-Rust rules)
# Rust rules:
- Always best practice.
- Always extensive doc strings: what the code is doing with project context
- Always clear comments.
- Always cargo tests (where possible).
- Never remove documentation.
- Always clear, meaningful, unique names (e.g. variables, functions).
- Always absolute file paths.
- Always error handling.
- Never unsafe code.
- Never use unwrap.

- Load what is needed when it is needed: Do not ever load a whole file or line, rarely load a whole anything. increment and load only what is required pragmatically. Do not fill 'state' with every possible piece of un-used information. Do not insecurity output information broadly in the case of errors and exceptions.

- Always defensive best practice
- Always error and exception handling: Every part of code, every process, function, and operation will fail at some point, if only because of cosmic-ray bit-flips (which are common), hardware failure, power-supply failure, adversarial attacks, etc. There must always be fail-safe error handling where production-release-build code handles issues and moves on without panic-crashing ever. Every failure must be handled smoothly: let it fail and move on. This does not mean that no function can return an error. Handling should occur where needed, e.g. before later functions are reached.

Somehow there seems to be no clear vocabulary for 'Do not stop.' When you come to something to handle, handle it:
- Handle and move on: Do not halt the program. 
- Handle and move on: Do not terminate the program.
- Handle and move on: Do not exit the program.
- Handle and move on: Do not crash the program.
- Handle and move on: Do not panic the program.
- Handle and move on: Do not coredump the program.
- Handle and move on: Do not stop the program.
- Handle and move on: Do not finish the program.

Comments and docs for functions and groups of functions must include project level information: To paraphrase Jack Welch, "The most dangerous thing in the world is a flawless operation that should never have been done in the first place." For projects, functions are not pure platonic abstractions; the project has a need that the function is or is not meeting. It happens constantly that a function does the wrong thing well and so this 'bug' is never detected. Project-level documentation and logic-level documentation are two different things that must both exist such that discrepancies must be identifiable; Project-level documentation, logic-level documentation, and the code, must align and align with user-needs, real conditions, and future conditions.

Safety, reliability, maintainability, fail-safe, communication-documentation, are the goals: not ideology, aesthetics, popularity, momentum-tradition, bad habits, convenience, nihilism, lazyness, lack of impulse control, etc. 

## No third party libraries (or very strictly avoid third party libraries where possible).

## Scale: Code should be future proof and scale well. The Y2K bug was not a wonderful feature, it was a horrendous mistake. Scale and size should be handled in a modular no-load way, not arbitrarily capped so that everything breaks.

## Rule of Thumb, ideals not absolute rules: Follow NASA's 'Power of 10 rules' where possible and sensible (as updated for 2025 and Rust (not narrowly 2006 c for embedded systems):
1. no unsafe stuff: 
- no recursion  
- no goto 
- no pointers 
- no preprocessor

2. upper bound on all normal-loops, failsafe for all always-loops

3. Pre-allocate all memory (no dynamic memory allocation)

4. Clear function scope and Data Ownership: Part of having a function be 'focused' means knowing if the function is in scope. Functions should be neither swiss-army-knife functions that do too many things, nor scope-less micro-functions that may be doing something that should not be done. Many functions should have a narrow focus and a short length, but definition of actual-project scope functionality must be explicit. Replacing one long clear in-scope function with 50 scope-agnostic generic sub-functions with no clear way of telling if they are in scope or how they interact (e.g. hidden indirect recursion) is unsafe. Rust's ownership and borrowing rules focus on Data ownership and hidden dependencies, making it even less appropriate to scatter borrowing and ownership over a spray of microfunctions purely for the ideology of turning every operation into a microfunction just for the sake of doing so. (See more in rule 9.)

5. Defensive programming: debug-assert, test-assert, prod safely check & handle, not 'assert!' panic 

Note: Terminology varies across "error" / "fail" / "exception" / "catch" / "case" et al. The standard terminology is 'error handling' but 'case handling' or 'issue handling' may be a more accurate description, especially where 'error' refers to the output when unable to handle a case (which becomes semantically paradoxical). The goal is not terminating / halting / ending / shutting down / stopping, etc., or crashing / failing / panicking / coredumping / undefined-behavior-ing, etc. the program when an expected case occurs. Here production and debugging/testing starkly diverge: during testing you want to see how (and where in the code) the program may 'fail' and where and when cases are encountered. In production the satellite must not fall out of the sky ever, regardless of how pedantically beautiful the error-message in the ball of flames may have been. 

For production-release code:
1. check and handle without panic/halt in production
2. return result (such as Result<T, E>) and smoothly handle errors (not halt-panic stopping the application): no assert!() outside of test-only code
Return Result<T, E>, with case/error/exception handling, so long as that is caught somewhere. Only in cases where there is no way (or no where) to handle the error-output should the function always return OK(), failing completely silently (sometimes internal-to-function error logging is best). Allow-to-fail and handle is not the same as no-handling. This is case-by case.
3. test assert: use #[cfg(test)] assert!() to test production binaries (not in prod or debug modes)
4. debug assert: use debug_assert! with  #[cfg(all(debug_assertions, not(test)))] to run tests in debug builds (not in prod, not in test)
5. note: #[cfg(debug_assertions)] and debug_assert! ARE active in test builds
6. use defensive programming with recovery of all issues at all times
- use cargo tests
- use debug_asserts
- do not leave assertions in production code.
- use no-panic error handling
- use Option
- use enums and structs
- check bounds
- check returns
- note: a test-flagged assert can test a production release build (whereas debug_assert cannot); cargo test --release
```
#[cfg(test)]
assert!(
```

e.g.
# "Assert & Catch-Handle" 3-part System

A three-part rule of thumb may be:

1. For Debug assertions: Only in debug builds, NOT in tests - use: #[cfg(all(debug_assertions, not(test)))]

2. For Test assertions: use in test functions themselves, not in the function body (easy to conflict with debug/prod handling)
E.g.
When we run a cargo test:
- The #[cfg(test)] assert compiles and is active
- the cargo-test calls string_concat_list_function()
- an assert! in the abc_function (not in the test) panics immediately inside the abc_function
- abc_function never reaches the production error handling
- so abc_function never returns an Err(...)
- so the cargo-test 'fails' with a panic, not with a cargo-test error result

3. Production catches: Always present, return production-safe no-heap terse errors (no panic, no open-ended data exfiltration), with unique error prefixes to identify the function, e.g. 'SCLF error: arg empty' for string_concat_list_function()



// template/example for check/assert format
//    =================================================
// // Debug-Assert, Test-Asset, Production-Catch-Handle
//    =================================================
// This is not included in production builds
// debug_assert: IS also active during test-builds
// use #[cfg(not(test))] to run in debug-build only: will panic
#[cfg(not(test))]
debug_assert!(
    INFOBAR_MESSAGE_BUFFER_SIZE > 0,
    "Info bar buffer must have non-zero capacity"
);

// this is included in debug builds AND test builds
#[cfg(all(debug_assertions, not(test)))]
{
xyz
}
                      

// note: this may be located only in cargo test functions
// This is not included in production builds
// assert: only when running cargo test: will panic
#[cfg(test)]
assert!(
    INFOBAR_MESSAGE_BUFFER_SIZE > 0,
    "Info bar buffer must have non-zero capacity"
);
// Catch & Handle without panic in production
// This IS included in production to safe-catch
if !INFOBAR_MESSAGE_BUFFER_SIZE == 0 {
    // state.set_info_bar_message("Config error");
    return Err(LinesError::GeneralAssertionCatchViolation(
        "zero buffer size error".into(),
    ));
}

Depending on the test, you may need a test-assert to be in a cargo-test function and not in the main function. 

Warning: Do not collide or mix up test-asserts and debug asserts, or forget that debug code also runs in test builds by default.; 
use #[cfg(all(debug_assertions, not(test)))] for debug build only (not test build).
use #[cfg(test)] assert!(  for test build only, not debug).
Give descriptive non-colliding names to cargo-tests and test sets.
            
Note: production-use characters and strings can be formatted, written, printed using modules such as Buffy
https://github.com/lineality/buffy_stack_format_write_module
instead of using standard Rust macros such as format! print! write! that use heap-memory. 


Note: Error messages must be unique per function (e.g. name of function (or abbreviation) in the error message). Colliding generic error messages that cannot be traced to a specific function are a significant liability. 


Avoid heap for error messages and for all things:
Is heap used for error messages because that is THE best way, the most secure, the most efficient, proper separate of debug testing vs. secure production code?
Or is heap used because of oversights and apathy: "it's future dev's problem, let's party."
We can use heap in debug/test modes/builds only.
Production software must not insecurely output debug diagnostics.
Debug information must not be included in production builds: "developers accidentally left development code in the software" is a classic error (not a desired design spec) that routinely leads to security and other issues. That is NOT supposed to happen. It is not coherent to insist the open ended heap output 'must' or 'should' be in a production build.

This is central to the question about testing vs. a pedantic ban on conditional compilation; not putting full traceback insecurity into production code is not a different operational process logic tree for process operations. 

Just like with the pedantic "all loops being bounded" rule, there is a fundamental exception: always-on loops must be the opposite.
With conditional compilations: code NEVER to EVER be in production-builds MUST be always "conditionally" excluded. This is not an OS conditional compilation or a hardware conditional compilation. This is an 'unsafe-testing-only or safe-production-code' condition.

Error messages and error outcomes in 'production' 'release' (real-use, not debug/testing) must not ever contain any information that could be a security vulnerability or attack surface. Failing to remove debugging inspection is a major category of security and hygiene problems.

Security: Error messages in production must NOT contain:
- File paths (can reveal system structure)
- File contents
- environment variables
- user, file, state, data
- internal implementation details
- etc.

All debug-prints not for production must be tagged with:
```
#[cfg(debug_assertions)]
```

Production output following an error / exception / case must be managed and defined, not not open to whatever an api or OS-call wants to dump out.

6. Manage ownership and borrowing

7. Manage return values: 
- use null-void return values 
- check non-void-null returns

8. Navigate debugging and testing on the one hand and not-dangerous conditional-compilation on the other hand:
- Here 'conditional compilation' is interpreted as significant changes to the overall 'tree' of operation depending on build settings/conditions, such as using different modules and basal functions. E.g. "GDPR compliance mode compilation"
- Any LLVM type compilation or build-flag will modify compilation details, but not the target tree logic of what the software does (arguably). 
- 2025+ "compilation" and "conditions" cannot be simplistically compared with single-architecture 1970 pdp-11-only C or similar embedded device compilation.

9. Communicate: 
- Use doc strings; use comments. 
- Document use-cases, edge-cases, and policies (These are project specific and cannot be telepathed from generic micro-function code. When a Mars satellite failed because one team used SI-metric units and another team did not, that problem could not have been detected by looking at, and auditing, any individual function in isolation without documentation. Breaking a process into innumerable undocumented micro-functions can make scope and policy impossible to track. To paraphrase Jack Welch: "The most dangerous thing in the world is a flawless operation that should never have been done in the first place.")

10. Use state-less operations when possible:
- a seemingly invisibly small increase in state often completely destroys projects
- expanding state destroys projects with unmaintainable over-reach

Vigilance: We should help support users and developers and the people who depend upon maintainable software. Maintainable code supports the future for us all.

