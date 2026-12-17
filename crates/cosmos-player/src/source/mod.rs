// Module: source
// Implements MediaSource and related types (C0-05)
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md sections §3.1, §3.2, §10.1, §11

use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};
use std::path::PathBuf;
use std::time::Duration;

use bytes::Bytes;
use url::Url;

use crate::error::HeaderError;

/// Media location: URL or file path
///
/// Defines where media content is located. Supports both network URLs
/// (HTTP/HTTPS) and local file paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaLocation {
    /// Network URL (HTTP/HTTPS)
    Url(Url),
    /// Local file path
    File(PathBuf),
}

/// Media source with optional HTTP headers
///
/// Represents a media source with its location and optional source-level
/// HTTP headers. Fields are private; use builder methods to construct.
///
/// See §3.1, §3.2 of the architecture specification.
#[derive(Clone)]
pub struct MediaSource {
    /// Media location (private)
    location: MediaLocation,
    /// Source HTTP headers (private map, case-insensitive names, last wins)
    ///
    /// Keyed by the lowercased header name; the value stores the original
    /// name casing and the header value.
    headers: BTreeMap<String, (String, String)>,
}

impl Debug for MediaSource {
    /// Formats the source without exposing header values (§8.2 redaction).
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("MediaSource")
            .field("location", &self.location)
            .field("header_count", &self.headers.len())
            .finish()
    }
}

impl PartialEq for MediaSource {
    fn eq(&self, other: &Self) -> bool {
        if self.location != other.location || self.headers.len() != other.headers.len() {
            return false;
        }
        self.headers.iter().zip(other.headers.iter()).all(
            |((left_key, (_left_name, left_value)), (right_key, (_right_name, right_value)))| {
                left_key == right_key && left_value == right_value
            },
        )
    }
}

impl Eq for MediaSource {}

impl MediaSource {
    /// Creates a new `MediaSource` with the given location
    ///
    /// # Arguments
    ///
    /// * `location` - The media location (URL or file path)
    ///
    /// # Examples
    ///
    /// ```
    /// use cosmos_player::{MediaSource, MediaLocation};
    /// use url::Url;
    ///
    /// let url = Url::parse("https://example.com/file.mp3").unwrap();
    /// let source = MediaSource::new(MediaLocation::Url(url));
    /// ```
    pub fn new(location: MediaLocation) -> Self {
        Self {
            location,
            headers: BTreeMap::new(),
        }
    }

    /// Adds or replaces an HTTP header for this source
    ///
    /// Uses a consuming builder pattern. Header names are compared
    /// case-insensitively; if a header with the same name already exists
    /// (case-insensitive), it is replaced (last value wins).
    ///
    /// Header names must be valid RFC 7230 tokens: ASCII letters, digits,
    /// and the characters `!#$%&'*+-.^_`|~`. Empty header values are
    /// allowed; values containing CR, LF, or other control characters
    /// that would break HTTP framing are rejected.
    ///
    /// # Arguments
    ///
    /// * `name` - Header name (e.g., "Authorization")
    /// * `value` - Header value (may be empty)
    ///
    /// # Returns
    ///
    /// * `Ok(MediaSource)` - New source with the header added/replaced
    /// * `Err(HeaderError)` - If the header name/value is invalid
    ///
    /// # Examples
    ///
    /// ```
    /// use cosmos_player::{MediaSource, MediaLocation};
    ///
    /// let mut source = MediaSource::new(MediaLocation::Url(url::Url::parse("https://example.com").unwrap()));
    /// let source = source.with_header("Authorization", "Bearer token").unwrap();
    /// ```
    pub fn with_header(mut self, name: &str, value: &str) -> Result<Self, HeaderError> {
        // Validate header name: non-empty RFC 7230 token
        if name.is_empty() {
            return Err(HeaderError::InvalidName("Empty header name".to_string()));
        }

        // Validate header name characters (RFC 7230 tchar). Non-ASCII
        // characters are rejected because they are not valid tokens.
        for c in name.chars() {
            if !is_tchar(c) {
                return Err(HeaderError::InvalidName(format!(
                    "Invalid character in header name: {}",
                    c
                )));
            }
        }

        // Validate header value: empty values are legal, but CR, LF, and
        // other control characters that would break HTTP framing are
        // rejected.
        for c in value.chars() {
            if is_invalid_value_char(c) {
                return Err(HeaderError::InvalidValue(format!(
                    "Invalid character in header value: {}",
                    c
                )));
            }
        }

        // Insert or replace case-insensitively. The map is keyed by the
        // lowercased name, so this replaces in place and preserves the
        // original name casing for sending (last value wins).
        self.headers
            .insert(name.to_lowercase(), (name.to_string(), value.to_string()));

        Ok(self)
    }
}

/// Returns true if `c` is a valid RFC 7230 `tchar` character, i.e. a
/// character that may appear in an HTTP header name.
fn is_tchar(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            '!' | '#'
                | '$'
                | '%'
                | '&'
                | '\''
                | '*'
                | '+'
                | '-'
                | '.'
                | '^'
                | '_'
                | '`'
                | '|'
                | '~'
        )
}

/// Returns true if `c` must be rejected in an HTTP header value.
///
/// CR and LF (and the other control characters) would break HTTP
/// framing. Space and horizontal tab are permitted, as are non-ASCII
/// characters, which are opaque to the source.
fn is_invalid_value_char(c: char) -> bool {
    if c == '\t' || c == ' ' {
        return false;
    }
    c < '\u{20}' || c == '\u{7f}'
}

/// Media metadata extracted from source or provided externally
///
/// Contains title, artist, album, and other metadata fields.
/// All fields are public as per §10.1 and §11 of the architecture specification
/// (recorded §1.2 exception, D-10).
#[derive(Debug, Clone, Default)]
pub struct MediaMetadata {
    /// Track title
    pub title: Option<String>,
    /// Track artists (list; order preserved, empty means none)
    pub artists: Vec<String>,
    /// Album title
    pub album: Option<String>,
    /// Album artist
    pub album_artist: Option<String>,
    /// Track genres
    pub genres: Vec<String>,
    /// Track number within album
    pub track_number: Option<u32>,
    /// Total tracks in album
    pub track_total: Option<u32>,
    /// Disc number within album
    pub disc_number: Option<u32>,
    /// Total discs in album
    pub disc_total: Option<u32>,
    /// Track duration
    pub duration: Option<Duration>,
    /// Embedded artwork data
    pub artwork_data: Option<ArtworkData>,
    /// URL to artwork (does not change source identity)
    pub artwork_url: Option<String>,
}

/// Embedded artwork data
///
/// Contains the binary artwork data and its MIME type.
/// CosmosPlayer does not handle artwork decoding or transformation (§10.2).
///
/// Public fields are a recorded §1.2 exception (D-10; §10.1, §11).
#[derive(Clone)]
pub struct ArtworkData {
    /// Binary artwork data
    pub data: Bytes,
    /// MIME type of the artwork (e.g., "image/jpeg", "image/png")
    pub mime_type: Option<String>,
}

impl Debug for ArtworkData {
    /// Formats the artwork without exposing its binary payload (§8.2 redaction).
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ArtworkData")
            .field("data_len", &self.data.len())
            .field("mime_type", &self.mime_type)
            .finish()
    }
}

/// Track identifier
///
/// A simple string-based track ID for selecting tracks.
///
/// The public field is a recorded §1.2 exception (D-10; §11 shows it public).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrackId(pub String);

/// Media track information
///
/// Represents a track available in a media source.
///
/// Public fields are a recorded §1.2 exception (D-10; §10.1, §11).
#[derive(Debug, Clone)]
pub struct MediaTrack {
    /// Track identifier
    pub id: TrackId,
    /// Track language (e.g., "en", "de")
    pub language: Option<String>,
    /// Track title
    pub title: Option<String>,
    /// Whether this is the default track
    pub is_default: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_source_new_location_variants() {
        // Test File location
        let file_path = PathBuf::from("/path/to/file.mp3");
        let file_source = MediaSource::new(MediaLocation::File(file_path.clone()));

        // Test URL location
        let url = Url::parse("https://example.com/file.mp3").unwrap();
        let url_source = MediaSource::new(MediaLocation::Url(url));

        // Verify they are different
        assert_ne!(file_source, url_source);
    }

    #[test]
    fn test_with_header_case_insensitive() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());
        let source = MediaSource::new(location);

        // Add first header
        let source = source.with_header("X-Test", "v1").unwrap();

        // Add header with different case (should replace)
        let source = source.with_header("x-test", "v2").unwrap();

        // Now add another different header
        let source = source.with_header("Content-Type", "audio/mpeg").unwrap();

        // Verify the headers (case is preserved as provided)
        assert_eq!(source.headers.len(), 2);
        assert_eq!(
            source.headers.get("x-test"),
            Some(&("x-test".to_string(), "v2".to_string()))
        ); // Last value wins, casing of last insertion preserved
        assert_eq!(
            source.headers.get("content-type"),
            Some(&("Content-Type".to_string(), "audio/mpeg".to_string()))
        );
    }

    #[test]
    fn test_with_header_case_insensitive_replacement() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());
        let source = MediaSource::new(location);

        // Repeated name (different case) replaces the previous value
        let source = source.with_header("X-Test", "v1").unwrap();
        let source = source.with_header("x-test", "v2").unwrap();

        // One header remains, with the last value and the casing of the last insertion
        assert_eq!(source.headers.len(), 1);
        assert_eq!(
            source.headers.get("x-test"),
            Some(&("x-test".to_string(), "v2".to_string()))
        );
    }

    #[test]
    fn test_with_header_distinct_headers() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());
        let source = MediaSource::new(location);

        let source = source.with_header("X-Test", "v1").unwrap();
        let source = source.with_header("Content-Type", "audio/mpeg").unwrap();

        // Exactly two entries, each with its own value and original casing
        assert_eq!(source.headers.len(), 2);
        assert_eq!(
            source.headers.get("x-test"),
            Some(&("X-Test".to_string(), "v1".to_string()))
        );
        assert_eq!(
            source.headers.get("content-type"),
            Some(&("Content-Type".to_string(), "audio/mpeg".to_string()))
        );
    }

    #[test]
    fn test_media_source_clone() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());
        let source = MediaSource::new(location)
            .with_header("X-Test", "v1")
            .unwrap();

        let clone = source.clone();

        // Cloned source is equal to the original
        assert_eq!(source, clone);

        // The clone does not alias mutable state: deriving a new source from
        // the clone leaves the original unchanged.
        let modified = clone.with_header("X-Test", "v2").unwrap();
        assert_eq!(
            source.headers.get("x-test"),
            Some(&("X-Test".to_string(), "v1".to_string()))
        );
        assert_eq!(
            modified.headers.get("x-test"),
            Some(&("X-Test".to_string(), "v2".to_string()))
        );
    }

    #[test]
    fn test_with_header_invalid_name() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        // Empty name should fail
        let source = MediaSource::new(location.clone());
        assert!(matches!(
            source.with_header("", "value"),
            Err(HeaderError::InvalidName(_))
        ));

        // Name with an invalid character should fail
        let source = MediaSource::new(location.clone());
        let source = source.with_header("X-Test", "value").unwrap();
        assert!(matches!(
            source.with_header("X-Test:Bad", "value"),
            Err(HeaderError::InvalidName(_))
        ));
    }

    #[test]
    fn test_with_header_rfc7230_names_accepted() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        // RFC 7230 tchar names that were previously rejected
        for name in ["X-Custom!", "X_Test", "X-Test"] {
            let source = MediaSource::new(location.clone());
            assert!(source.with_header(name, "value").is_ok(), "name {name}");
        }

        // Every character of the tchar set is accepted in a name
        let tchars: String = ('a'..='z')
            .chain('A'..='Z')
            .chain('0'..='9')
            .chain("!#$%&'*+-.^_`|~".chars())
            .collect();
        let source = MediaSource::new(location.clone());
        assert!(source.with_header(&tchars, "value").is_ok());

        // Empty values are legal HTTP and must be accepted
        let source = MediaSource::new(location.clone());
        assert!(source.with_header("X-Empty", "").is_ok());
    }

    #[test]
    fn test_with_header_rejects_injection_names() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        // Space, colon, CR, and LF are not valid tchar characters
        for name in ["", "X Test", "X:Test", "X\rTest", "X\nTest"] {
            let source = MediaSource::new(location.clone());
            assert!(
                matches!(
                    source.with_header(name, "value"),
                    Err(HeaderError::InvalidName(_))
                ),
                "name {name:?}"
            );
        }
    }

    #[test]
    fn test_with_header_invalid_value() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        // Empty value is legal HTTP and must be accepted
        let source = MediaSource::new(location.clone());
        assert!(source.with_header("X-Test", "").is_ok());

        // Value containing CR should fail
        let source = MediaSource::new(location.clone());
        assert!(matches!(
            source.with_header("X-Test", "bad\rvalue"),
            Err(HeaderError::InvalidValue(_))
        ));

        // Value containing LF should fail
        let source = MediaSource::new(location.clone());
        assert!(matches!(
            source.with_header("X-Test", "bad\nvalue"),
            Err(HeaderError::InvalidValue(_))
        ));
    }

    #[test]
    fn test_media_source_equality_order_independence() {
        // Test that header order does not affect equality (R-02)
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        let source1 = MediaSource::new(location.clone())
            .with_header("A", "1")
            .unwrap()
            .with_header("B", "2")
            .unwrap();

        let source2 = MediaSource::new(location.clone())
            .with_header("B", "2")
            .unwrap()
            .with_header("A", "1")
            .unwrap();

        // These should be equal despite different insertion order
        assert_eq!(source1, source2);
    }

    #[test]
    fn test_media_source_equality_case_insensitive_headers() {
        // Header names are compared case-insensitively (R-02 / §3.2, §3.3).
        // Insertion order of headers is irrelevant and original casing is
        // preserved for sending, but identity comparison must treat
        // `Authorization` and `authorization` as the same header name.
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        let source1 = MediaSource::new(location.clone())
            .with_header("Authorization", "t")
            .unwrap();

        let source2 = MediaSource::new(location)
            .with_header("authorization", "t")
            .unwrap();

        assert_eq!(source1, source2);
    }

    #[test]
    fn test_media_source_equality_different_values() {
        // Test that different header values are not equal (R-02)
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        let source1 = MediaSource::new(location.clone())
            .with_header("Authorization", "t1")
            .unwrap();

        let source2 = MediaSource::new(location.clone())
            .with_header("authorization", "t2")
            .unwrap();

        // These should NOT be equal due to different values
        assert_ne!(source1, source2);
    }

    #[test]
    fn test_media_source_equality_different_locations() {
        // Test that different locations are not equal (R-02)
        let location1 = MediaLocation::Url(Url::parse("https://example.com").unwrap());
        let location2 = MediaLocation::Url(Url::parse("https://other.com").unwrap());

        let source1 = MediaSource::new(location1)
            .with_header("Authorization", "t")
            .unwrap();

        let source2 = MediaSource::new(location2)
            .with_header("authorization", "t")
            .unwrap();

        // These should NOT be equal due to different locations
        assert_ne!(source1, source2);
    }

    #[test]
    fn test_media_source_equality_repeated_name_replacement() {
        // Test that repeated header name replacement still works correctly (R-02)
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());

        let source1 = MediaSource::new(location.clone())
            .with_header("Authorization", "t1")
            .unwrap()
            .with_header("authorization", "t2") // This should replace the previous
            .unwrap();

        let source2 = MediaSource::new(location)
            .with_header("authorization", "t2")
            .unwrap();

        // These should be equal (last value wins, so both have "t2")
        assert_eq!(source1, source2);
    }

    #[test]
    fn test_media_metadata_default() {
        let metadata = MediaMetadata::default();

        assert!(metadata.title.is_none());
        assert!(metadata.artists.is_empty());
        assert!(metadata.album.is_none());
        assert!(metadata.album_artist.is_none());
        assert!(metadata.genres.is_empty());
        assert!(metadata.track_number.is_none());
        assert!(metadata.track_total.is_none());
        assert!(metadata.disc_number.is_none());
        assert!(metadata.disc_total.is_none());
        assert!(metadata.duration.is_none());
        assert!(metadata.artwork_data.is_none());
        assert!(metadata.artwork_url.is_none());
    }

    #[test]
    fn test_media_metadata_duration() {
        // Default metadata has no duration
        assert!(MediaMetadata::default().duration.is_none());

        // Field stores a std duration
        let metadata = MediaMetadata {
            duration: Some(Duration::from_millis(1500)),
            ..Default::default()
        };
        assert_eq!(metadata.duration, Some(Duration::from_millis(1500)));
    }

    #[test]
    fn test_track_id_creation() {
        let track_id = TrackId("track-123".into());
        assert_eq!(track_id.0, "track-123");
    }

    #[test]
    fn test_media_track_creation() {
        let track = MediaTrack {
            id: TrackId("track-123".into()),
            language: Some("en".to_string()),
            title: Some("My Track".to_string()),
            is_default: true,
        };

        assert_eq!(track.id.0, "track-123");
        assert_eq!(track.language, Some("en".to_string()));
        assert_eq!(track.title, Some("My Track".to_string()));
        assert!(track.is_default);
    }

    #[test]
    fn test_artwork_data_creation() {
        let data = bytes::Bytes::from(vec![0x89, 0x50, 0x4E, 0x47]); // PNG header
        let artwork = ArtworkData {
            data,
            mime_type: None,
        };

        assert_eq!(artwork.data.len(), 4);
        assert!(artwork.mime_type.is_none());
    }

    #[test]
    fn test_media_source_debug_redacts_header_values() {
        let location = MediaLocation::Url(Url::parse("https://example.com").unwrap());
        let source = MediaSource::new(location)
            .with_header("Authorization", "Bearer super-secret-token")
            .unwrap()
            .with_header("Cookie", "session=secret-cookie")
            .unwrap();

        let output = format!("{source:?}");
        assert!(output.contains("MediaSource"));
        assert!(output.contains("header_count: 2"));
        assert!(!output.contains("super-secret-token"));
        assert!(!output.contains("secret-cookie"));
        assert!(!output.contains("Bearer"));
        assert!(!output.contains("session="));
    }

    #[test]
    fn test_artwork_data_debug_redacts_payload() {
        let artwork = ArtworkData {
            data: Bytes::from_static(b"UNIQUE_ARTWORK_PAYLOAD"),
            mime_type: Some("image/png".to_string()),
        };

        let output = format!("{artwork:?}");
        assert!(output.contains("ArtworkData"));
        assert!(output.contains("data_len: 22"));
        assert!(output.contains("image/png"));
        assert!(!output.contains("UNIQUE_ARTWORK_PAYLOAD"));
    }

    #[test]
    fn test_media_metadata_debug_redacts_artwork_payload() {
        let metadata = MediaMetadata {
            artwork_data: Some(ArtworkData {
                data: Bytes::from_static(b"UNIQUE_ARTWORK_PAYLOAD"),
                mime_type: None,
            }),
            ..Default::default()
        };

        let output = format!("{metadata:?}");
        assert!(output.contains("data_len: 22"));
        assert!(!output.contains("UNIQUE_ARTWORK_PAYLOAD"));
    }
}
