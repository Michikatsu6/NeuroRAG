use std::fs;

pub fn read_document(path: &str) -> String {
    let res = fs::read_to_string(path);
    res.unwrap()
}

pub fn parse_pdf(path: &str) -> Vec<String> {
    let res = pdf_extract::extract_text_by_pages(path);
    res.unwrap()
}

pub struct Page {
    pub number: usize,
    pub content: String,
}

pub fn create_page(content: String, number: usize) -> Page {
    Page {
        number: number,
        content: content,
    }
}

pub fn create_struct(pages: Vec<String>) -> Vec<Page> {
    pages
        .into_iter()
        .enumerate()
        .map(|i, page| create_page(page, i+1))
        .collect()
}
