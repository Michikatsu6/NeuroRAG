use std::fs;

pub fn read_document(path: &str) -> String {
    let res = fs::read_to_string(path);
    res.unwrap()
}

pub fn parse_pdf(path: &str) -> Vec<String> {
    let res = pdf_extract::extract_text_by_pages(path);
    res.unwrap()
}
