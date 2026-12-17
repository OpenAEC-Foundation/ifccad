//! Content-based storage for a typed CAD projection. Use the IFCX reader
//! directly when the application also needs the immutable JSON source graph.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfccadEncoding {
    Json,
    Cbor,
}

/// Storage choices for a .ifccad file. Compression uses Zstd level 3 on write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IfccadStorage {
    pub encoding: IfccadEncoding,
    pub compressed: bool,
}

/// Only a strict reader may construct this value. Extracting the document
/// consumes the proof so a subsequent edit cannot reuse it.
#[derive(Debug)]
pub struct LoadedIfccadDrawing {
    document: IfccadDocument,
    storage: IfccadStorage,
}

impl LoadedIfccadDrawing {
    pub fn document(&self) -> &IfccadDocument {
        &self.document
    }
    pub fn storage(&self) -> IfccadStorage {
        self.storage
    }
    pub fn into_document(self) -> IfccadDocument {
        self.document
    }
}

#[derive(Debug, thiserror::Error)]
pub enum IfccadDrawingError {
    #[error(transparent)]
    Json(#[from] IfccadReadError),
    #[error(transparent)]
    Cbor(#[from] IfccadCborReadError),
    #[error(transparent)]
    WriteJson(#[from] IfccadEncodeError),
    #[error(transparent)]
    WriteCbor(#[from] IfccadCborEncodeError),
    #[error("Zstd-compressed IFCCAD is unavailable in this build")]
    CompressionUnavailable,
    #[cfg(feature = "ifccad-cbor-zstd")]
    #[error(transparent)]
    Frame(#[from] IfccadCborZstdReadError),
    #[cfg(feature = "ifccad-cbor-zstd")]
    #[error(transparent)]
    WriteFrame(#[from] IfccadCborZstdEncodeError),
    #[cfg(feature = "ifccad-cbor-zstd")]
    #[error("IFCCAD JSON Zstd compression failed: {0}")]
    Compression(#[source] std::io::Error),
    #[cfg(feature = "ifccad-cbor-zstd")]
    #[error("Zstd readback did not reproduce the validated JSON payload")]
    Mismatch,
}

/// Read a typed drawing using default reader limits. Decompress at most once.
/// A signature selects the parser, never the validity of the payload.
pub fn load_ifccad_drawing(bytes: &[u8]) -> Result<LoadedIfccadDrawing, IfccadDrawingError> {
    let compressed = bytes.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]);
    #[cfg(feature = "ifccad-cbor-zstd")]
    let buffer;
    let payload = if compressed {
        #[cfg(not(feature = "ifccad-cbor-zstd"))]
        return Err(IfccadDrawingError::CompressionUnavailable);
        #[cfg(feature = "ifccad-cbor-zstd")]
        {
            buffer = read::decode_frame(bytes, Default::default())?;
            buffer.as_slice()
        }
    } else {
        bytes
    };
    let (encoding, document) = if payload.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
        (
            IfccadEncoding::Json,
            load_ifccad_bytes(payload, Default::default())?.into_document(),
        )
    } else {
        (
            IfccadEncoding::Cbor,
            load_ifccad_cbor_bytes(payload, Default::default())?.into_document(),
        )
    };
    Ok(LoadedIfccadDrawing {
        document,
        storage: IfccadStorage {
            encoding,
            compressed,
        },
    })
}

impl IfccadStorage {
    /// Write only the typed projection. Each writer checks its output before returning.
    pub fn encode(self, drawing: &IfccadDocument) -> Result<Vec<u8>, IfccadDrawingError> {
        use IfccadEncoding::*;
        match (self.encoding, self.compressed) {
            (Json, false) => Ok(encode_ifccad_document(drawing)?.into_bytes()),
            (Cbor, false) => Ok(encode_ifccad_cbor_document(drawing)?.into_bytes()),
            #[cfg(not(feature = "ifccad-cbor-zstd"))]
            (_, true) => Err(IfccadDrawingError::CompressionUnavailable),
            #[cfg(feature = "ifccad-cbor-zstd")]
            (Cbor, true) => {
                let bytes =
                    encode_ifccad_cbor_zstd_document(drawing, Default::default())?.into_bytes();
                Ok(bytes)
            }
            #[cfg(feature = "ifccad-cbor-zstd")]
            (Json, true) => {
                // The JSON writer already strictly reads back its bytes. Verify
                // the transport reproduces those exact bytes without reparsing.
                let raw = encode_ifccad_document(drawing)?;
                let encoded = encode::encode_frame(raw.bytes(), 3)
                    .map_err(IfccadDrawingError::Compression)?;
                if read::decode_frame(&encoded, Default::default())? != raw.bytes() {
                    return Err(IfccadDrawingError::Mismatch);
                }
                Ok(encoded)
            }
        }
    }
}
