mod nibble_script_module;

use nibble_script_module::{
    NibbleError, NibbleResult, nibbletxt_to_nibble_script_utf8txt_file,
    nibbletxts_dir_to_utf8txt_nibble_script_file_txtfiles_dir, read_nibble_script_to_terminal,
    txt_file_to_nibble_script_to_terminal, txt_file_to_nibbletxt_file,
    txt_file_to_utf8_nibblescript_file, txt_files_dir_to_nibbletxt_files_dir,
    txt_files_dir_to_utf8_nibblescript_files_dir,
};

use std::env;
use std::fs::File;
use std::io::Write;
// =============================================================================
// DEMO MAIN
// =============================================================================

// fn main() -> NibbleResult<()> {
//     println!("\n{}", "=".repeat(70));
//     println!("NIBBLE SCRIPT DEMONSTRATION");
//     println!("{}\n", "=".repeat(70));

//     // Get current directory
//     let current_dir = env::current_dir().map_err(|_| NibbleError::InvalidPath)?;

//     // Step 1: Create hello.txt with sample content
//     println!("Step 1: Creating hello.txt with sample content...");
//     let hello_path = current_dir.join("hello.txt");
//     let mut hello_file = File::create(&hello_path).map_err(|_| NibbleError::NoWriteFile)?;
//     hello_file
//         .write_all(b"Hello World!")
//         .map_err(|_| NibbleError::NoWriteFile)?;
//     hello_file.flush().map_err(|_| NibbleError::NoWriteFile)?;
//     println!("  Created: {}", hello_path.display());
//     println!("  Content: \"Hello World!\"\n");

//     // Step 2: Convert to .nibbletxt (alpha mode)
//     println!("Step 2: Converting to binary .nibbletxt (alpha mode)...");
//     let nibbletxt_path = txt_file_to_nibbletxt_file(&hello_path, false)?;
//     println!("  Created: {}\n", nibbletxt_path.display());

//     // Step 3: Display original processed to terminal (alpha mode, lowercase)
//     println!("{}", "=".repeat(70));
//     println!("ALPHA MODE - LOWERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, true, false)?;
//     println!("\n");

//     // Step 4: Display from binary .nibbletxt (alpha mode, lowercase)
//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_path, true, false)?;
//     println!("\n");

//     // Step 5: Display alpha mode uppercase
//     println!("{}", "=".repeat(70));
//     println!("ALPHA MODE - UPPERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, false, false)?;
//     println!("\n");

//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_path, false, false)?;
//     println!("\n");

//     // Step 6: Create alphanumeric version
//     println!("{}", "=".repeat(70));
//     println!("ALPHANUMERIC MODE - LOWERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Creating alphanumeric .nibbletxt...");
//     let nibbletxt_alphanum_path = txt_file_to_nibbletxt_file(&hello_path, true)?;
//     println!("  Created: {}\n", nibbletxt_alphanum_path.display());

//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, true, true)?;
//     println!("\n");

//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_alphanum_path, true, true)?;
//     println!("\n");

//     // Step 7: Display alphanumeric mode uppercase
//     println!("{}", "=".repeat(70));
//     println!("ALPHANUMERIC MODE - UPPERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, false, true)?;
//     println!("\n");

//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_alphanum_path, false, true)?;
//     println!("\n");

//     // Step 8: Show file sizes
//     println!("{}", "=".repeat(70));
//     println!("FILE SIZE COMPARISON");
//     println!("{}", "=".repeat(70));

//     let original_size = std::fs::metadata(&hello_path).map(|m| m.len()).unwrap_or(0);
//     let alpha_size = std::fs::metadata(&nibbletxt_path)
//         .map(|m| m.len())
//         .unwrap_or(0);
//     let alphanum_size = std::fs::metadata(&nibbletxt_alphanum_path)
//         .map(|m| m.len())
//         .unwrap_or(0);

//     println!("Original hello.txt:           {} bytes", original_size);
//     println!("Alpha mode .nibbletxt:        {} bytes", alpha_size);
//     println!("Alphanumeric mode .nibbletxt: {} bytes", alphanum_size);
//     println!();

//     println!("{}", "=".repeat(70));
//     println!("DEMONSTRATION COMPLETE");
//     println!("{}", "=".repeat(70));
//     println!("Files created in current directory:");
//     println!("  - hello.txt");
//     println!("  - hello.nibbletxt (alpha mode)");
//     println!("  - 1_hello.nibbletxt (alphanumeric mode)");
//     println!();

//     Ok(())
// }

// =============================================================================
// DEMO MAIN - COMPREHENSIVE DEMONSTRATION
// =============================================================================

fn main() -> NibbleResult<()> {
    println!("\n{}", "=".repeat(70));
    println!("NIBBLE SCRIPT COMPREHENSIVE DEMONSTRATION");
    println!("{}\n", "=".repeat(70));

    // Get current directory
    let current_dir = env::current_dir().map_err(|_| NibbleError::InvalidPath)?;

    // ==========================================================================
    // PART 1: SINGLE FILE OPERATIONS
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 1: SINGLE FILE OPERATIONS");
    println!("{}\n", "=".repeat(70));

    // Step 1: Create hello.txt with sample content
    println!("Step 1: Creating hello.txt with sample content...");
    let hello_path = current_dir.join("hello.txt");
    let mut hello_file = File::create(&hello_path).map_err(|_| NibbleError::NoWriteFile)?;
    hello_file
        .write_all(b"Hello World!")
        .map_err(|_| NibbleError::NoWriteFile)?;
    hello_file.flush().map_err(|_| NibbleError::NoWriteFile)?;
    println!("  Created: {}", hello_path.display());
    println!("  Content: \"Hello World!\"\n");

    // Step 2: Convert to .nibbletxt (alpha mode)
    println!("Step 2: Converting to binary .nibbletxt (alpha mode)...");
    let nibbletxt_path = txt_file_to_nibbletxt_file(&hello_path, false)?;
    println!("  Created: {}\n", nibbletxt_path.display());

    // Step 3: Display original processed to terminal (alpha mode, lowercase)
    println!("{}", "-".repeat(70));
    println!("ALPHA MODE - LOWERCASE");
    println!("{}", "-".repeat(70));
    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, true, false)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_path, true, false)?;
    println!("\n");

    // Step 4: Display alpha mode uppercase
    println!("{}", "-".repeat(70));
    println!("ALPHA MODE - UPPERCASE");
    println!("{}", "-".repeat(70));
    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, false, false)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_path, false, false)?;
    println!("\n");

    // Step 5: Create alphanumeric version
    println!("{}", "-".repeat(70));
    println!("ALPHANUMERIC MODE - LOWERCASE");
    println!("{}", "-".repeat(70));
    println!("Creating alphanumeric .nibbletxt...");
    let nibbletxt_alphanum_path = txt_file_to_nibbletxt_file(&hello_path, true)?;
    println!("  Created: {}\n", nibbletxt_alphanum_path.display());

    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, true, true)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_alphanum_path, true, true)?;
    println!("\n");

    // Step 6: Display alphanumeric mode uppercase
    println!("{}", "-".repeat(70));
    println!("ALPHANUMERIC MODE - UPPERCASE");
    println!("{}", "-".repeat(70));
    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, false, true)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_alphanum_path, false, true)?;
    println!("\n");

    // ==========================================================================
    // PART 2: UTF-8 TEXT FILE OUTPUT
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 2: UTF-8 TEXT FILE OUTPUT (HUMAN-READABLE)");
    println!("{}\n", "=".repeat(70));

    // Step 7: Create human-readable nibble-script file from plaintext
    println!("Step 7: Creating nibble-script .txt file from plaintext...");
    let nibblescript_txt_path = txt_file_to_utf8_nibblescript_file(&hello_path, true, false)?;
    println!("  Created: {}", nibblescript_txt_path.display());

    let content =
        std::fs::read_to_string(&nibblescript_txt_path).map_err(|_| NibbleError::NoReadFile)?;
    println!("  Content: {:?}\n", content);

    // Step 8: Create decoded .txt file from binary .nibbletxt
    println!("Step 8: Creating decoded .txt file from binary .nibbletxt...");
    let decoded_txt_path = nibbletxt_to_nibble_script_utf8txt_file(&nibbletxt_path, false, false)?;
    println!("  Created: {}", decoded_txt_path.display());

    let content =
        std::fs::read_to_string(&decoded_txt_path).map_err(|_| NibbleError::NoReadFile)?;
    println!("  Content: {:?}\n", content);

    // ==========================================================================
    // PART 3: DIRECTORY BATCH OPERATIONS
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 3: DIRECTORY BATCH OPERATIONS");
    println!("{}\n", "=".repeat(70));

    // Step 9: Create test directory with multiple files
    println!("Step 9: Creating test directory with sample files...");
    let test_dir = current_dir.join("demo_batch_test");
    std::fs::create_dir_all(&test_dir).map_err(|_| NibbleError::NoWriteFile)?;

    // Create 3 test files
    for i in 1..=3 {
        let file_path = test_dir.join(format!("sample{}.txt", i));
        let mut file = File::create(&file_path).map_err(|_| NibbleError::NoWriteFile)?;
        let content = format!("Sample text number {}!", i);
        file.write_all(content.as_bytes())
            .map_err(|_| NibbleError::NoWriteFile)?;
    }
    println!("  Created directory: {}", test_dir.display());
    println!("  Created 3 sample .txt files\n");

    // Step 10a: Batch convert to .nibbletxt
    println!("Step 10a: Batch converting .txt files to .nibbletxt...Alphabetics");
    let (success, total) = txt_files_dir_to_nibbletxt_files_dir(&test_dir, false)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!("  Created .nibbletxt files in {}\n", test_dir.display());

    // Step 10b: Batch convert to .nibbletxt
    println!("Step 10b: Batch converting .txt files to .nibbletxt...Numbers");
    let (success, total) = txt_files_dir_to_nibbletxt_files_dir(&test_dir, true)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!("  Created .nibbletxt files in {}\n", test_dir.display());

    // Step 11: Batch convert to nibble-script .txt
    println!("Step 11: Batch converting .txt files to nibble-script .txt...");
    let (success, total) = txt_files_dir_to_utf8_nibblescript_files_dir(&test_dir, true, false)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!(
        "  Created _nibblescript.txt files in {}\n",
        test_dir.display()
    );

    // Step 12: Batch decode .nibbletxt to .txt
    println!("Step 12: Batch decoding .nibbletxt files to .txt...");
    let (success, total) =
        nibbletxts_dir_to_utf8txt_nibble_script_file_txtfiles_dir(&test_dir, false, false)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!("  Created _decoded.txt files in {}\n", test_dir.display());

    // ==========================================================================
    // PART 4: FILE SIZE COMPARISON
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 4: FILE SIZE COMPARISON");
    println!("{}\n", "=".repeat(70));

    let original_size = std::fs::metadata(&hello_path).map(|m| m.len()).unwrap_or(0);
    let alpha_size = std::fs::metadata(&nibbletxt_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let alphanum_size = std::fs::metadata(&nibbletxt_alphanum_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let nibblescript_size = std::fs::metadata(&nibblescript_txt_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let decoded_size = std::fs::metadata(&decoded_txt_path)
        .map(|m| m.len())
        .unwrap_or(0);

    println!("Original hello.txt:                {} bytes", original_size);
    println!("Alpha mode .nibbletxt (binary):    {} bytes", alpha_size);
    println!("Alphanumeric .nibbletxt (binary):  {} bytes", alphanum_size);
    println!(
        "Nibble-script .txt (readable):     {} bytes",
        nibblescript_size
    );
    println!("Decoded .txt (readable):           {} bytes", decoded_size);
    println!();

    // ==========================================================================
    // SUMMARY
    // ==========================================================================

    println!("{}", "=".repeat(70));
    println!("DEMONSTRATION COMPLETE");
    println!("{}", "=".repeat(70));
    println!("Files created in current directory:");
    println!("  - hello.txt (original)");
    println!("  - hello.nibbletxt (alpha mode binary)");
    println!("  - 1_hello.nibbletxt (alphanumeric mode binary)");
    println!("  - hello_nibblescript.txt (human-readable)");
    println!("  - hello_decoded.txt (decoded from binary)");
    println!();
    println!("Directory created with batch operations:");
    println!("  - demo_batch_test/");
    println!("    - sample1.txt, sample2.txt, sample3.txt (originals)");
    println!("    - sample1.nibbletxt, sample2.nibbletxt, sample3.nibbletxt (binaries)");
    println!("    - sample1_nibblescript.txt, etc. (human-readable)");
    println!("    - sample1_decoded.txt, etc. (decoded)");
    println!();

    Ok(())
}
