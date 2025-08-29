use leptos_router::{
    AsPath, ParamSegment, PartialPathMatch, PathSegment, PossibleRouteMatch, StaticSegment,
};

use super::routes::Routes;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StaticSegmentList<T: AsPath + std::fmt::Debug> {
    segments: Vec<StaticSegment<T>>,
}

impl From<&'static str> for StaticSegmentList<&'static str> {
    fn from(path: &'static str) -> Self {
        let segments = path
            .trim_start_matches("/")
            .split("/")
            .map(StaticSegment)
            .collect();

        Self { segments }
    }
}

impl<T> PossibleRouteMatch for StaticSegmentList<T>
where
    T: AsPath + std::fmt::Debug,
{
    fn optional(&self) -> bool {
        false
    }

    fn test<'a>(&self, path: &'a str) -> Option<PartialPathMatch<'a>> {
        let mut matched_len = 0;
        let mut remaining = path;

        for segment in &self.segments {
            let current_match = segment.test(remaining);
            if let Some(current_match) = current_match {
                remaining = current_match.remaining();
                matched_len += current_match.matched().len();
            } else {
                return None;
            }
        }

        let partial_match = PartialPathMatch::new(remaining, Vec::new(), &path[0..matched_len]);

        Some(partial_match)
    }

    fn generate_path(&self, path: &mut Vec<PathSegment>) {
        // Add each segment's contribution to the path
        for segment in &self.segments {
            segment.generate_path(path);
        }
    }
}

pub trait LeptosRoutes<T> {
    fn list_segments() -> T;
    fn new_segments() -> T;
    fn edit_segments() -> (StaticSegmentList<&'static str>, ParamSegment);
    fn read_segments() -> (StaticSegmentList<&'static str>, ParamSegment);
}

impl<T: Routes> LeptosRoutes<StaticSegmentList<&'static str>> for T {
    fn list_segments() -> StaticSegmentList<&'static str> {
        T::list_path().into()
    }

    fn new_segments() -> StaticSegmentList<&'static str> {
        T::new_path().into()
    }

    fn edit_segments() -> (StaticSegmentList<&'static str>, ParamSegment) {
        (T::edit_path().into(), ParamSegment(T::edit_param()))
    }

    fn read_segments() -> (StaticSegmentList<&'static str>, ParamSegment) {
        (T::read_path().into(), ParamSegment(T::read_param()))
    }
}

/* ========================================================== */
/*                        🧪 TESTS 🧪                         */
/* ========================================================== */

#[cfg(test)]
mod tests {
    use leptos_router::PathSegment;

    use super::*;

    #[test]
    fn test_empty_path() {
        let segment_list = StaticSegmentList::from("");
        let path = "/some/path";
        let result = segment_list.test(path);
        assert!(result.is_some());
        assert_eq!(result.expect("Failed to match").remaining(), path);
    }

    #[test]
    fn test_single_segment_match() {
        let segment_list = StaticSegmentList::from("foo");
        let path = "/foo";
        let result = segment_list.test(path);
        assert!(result.is_some());
        let matched = result.expect("Failed to match");
        assert_eq!(matched.matched(), "/foo");
        assert_eq!(matched.remaining(), "");
        assert!(matched.params().is_empty());
    }

    #[test]
    fn test_single_segment_mismatch() {
        let segment_list = StaticSegmentList::from("foo");
        let path = "/bar";
        let result = segment_list.test(path);
        assert!(result.is_none());
    }

    #[test]
    fn test_multiple_segments_match() {
        let segment_list = StaticSegmentList::from("foo/bar/baz");
        let path = "/foo/bar/baz";
        let result = segment_list.test(path);
        assert!(result.is_some());
        let matched = result.expect("Failed to match");
        assert_eq!(matched.matched(), "/foo/bar/baz");
        assert_eq!(matched.remaining(), "");
        assert!(matched.params().is_empty());
    }

    #[test]
    fn test_multiple_segments_with_trailing_slash() {
        let segment_list = StaticSegmentList::from("foo/bar");
        let path = "/foo/bar/";
        let result = segment_list.test(path);
        assert!(result.is_some());
        let matched = result.expect("Failed to match");
        assert_eq!(matched.matched(), "/foo/bar");
        assert_eq!(matched.remaining(), "/");
    }

    #[test]
    fn test_multiple_segments_with_remaining_path() {
        let segment_list = StaticSegmentList::from("foo/bar");
        let path = "/foo/bar/baz/qux";
        let result = segment_list.test(path);
        assert!(result.is_some());
        let matched = result.expect("Failed to match");
        assert_eq!(matched.matched(), "/foo/bar");
        assert_eq!(matched.remaining(), "/baz/qux");
    }

    #[test]
    fn test_partial_segments_mismatch() {
        let segment_list = StaticSegmentList::from("foo/bar/baz");
        let path = "/foo/xyz/baz";
        let result = segment_list.test(path);
        assert!(result.is_none());
    }

    #[test]
    fn test_empty_segments_match_empty_path() {
        let segment_list = StaticSegmentList::from("");
        let path = "";
        let result = segment_list.test(path);
        assert!(result.is_some());
    }

    #[test]
    fn test_generate_path() {
        let segment_list = StaticSegmentList::from("foo/bar/baz");
        let mut path_segments = Vec::new();
        segment_list.generate_path(&mut path_segments);

        assert_eq!(path_segments.len(), 3);
        assert_eq!(path_segments[0], PathSegment::Static("foo".into()));
        assert_eq!(path_segments[1], PathSegment::Static("bar".into()));
        assert_eq!(path_segments[2], PathSegment::Static("baz".into()));
    }
}
