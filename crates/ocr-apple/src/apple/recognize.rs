use gateway_ocr::{OcrError, Reading};
use objc2::AnyThread;
use objc2::rc::{Retained, autoreleasepool};
use objc2_foundation::{NSArray, NSData, NSDictionary, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
};

use super::found::reading;

/// One run of Vision over an encoded picture of `size`: accurate, and with no
/// language correction, so that the words are the ones on the page.
pub(super) fn recognize(
    encoded: &[u8],
    size: (u32, u32),
    languages: &[String],
) -> Result<Reading, OcrError> {
    autoreleasepool(|_| {
        let request = request(languages)?;
        let data = NSData::with_bytes(encoded);
        let handler = VNImageRequestHandler::initWithData_options(
            VNImageRequestHandler::alloc(),
            &data,
            &NSDictionary::new(),
        );
        let plain: Retained<VNRequest> =
            Retained::into_super(Retained::into_super(request.clone()));
        let requests = NSArray::from_retained_slice(&[plain]);
        let performed = handler.performRequests_error(&requests);
        performed.map_err(|_| OcrError::Unreadable)?;
        let results = request.results().ok_or(OcrError::Failed)?;
        reading(&results, size)
    })
}

#[expect(
    unsafe_code,
    reason = "the list of languages takes no argument and owns what it gives"
)]
fn request(languages: &[String]) -> Result<Retained<VNRecognizeTextRequest>, OcrError> {
    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
    request.setUsesLanguageCorrection(false);
    let known = unsafe { request.supportedRecognitionLanguagesAndReturnError() };
    let known = known.map_err(|_| OcrError::Failed)?;
    let wanted: Vec<_> = languages
        .iter()
        .map(|tag| NSString::from_str(tag))
        .collect();
    if !wanted.iter().all(|tag| known.containsObject(tag)) {
        return Err(OcrError::UnknownLanguage);
    }
    request.setRecognitionLanguages(&NSArray::from_retained_slice(&wanted));
    Ok(request)
}
