use ocl::{parse, FromOcl, FromOclValue, FromOclError, Element};

// Manual implementation to test the trait works
struct ManualPackage {
    name: String,
    version: Option<String>,
}

impl FromOcl for ManualPackage {
    fn from_element(element: &Element) -> Result<Self, FromOclError> {
        let name = element
            .positional_attr(0)
            .ok_or_else(|| FromOclError::missing_positional(0))
            .and_then(|v| String::from_value(v))?;

        let version = element
            .named_attr("version")
            .map(|v| String::from_value(v))
            .transpose()?;

        Ok(ManualPackage { name, version })
    }
}

#[test]
fn test_manual_from_ocl() {
    let input = include_str!("fixtures/nested.ocl");
    let doc = parse(input).unwrap();

    let pkg = ManualPackage::from_element(&doc.elements[0]).unwrap();
    assert_eq!(pkg.name, "myapp");
    assert_eq!(pkg.version, None);
}

#[test]
fn test_manual_from_ocl_with_version() {
    let doc = parse(r#"package "myapp" version="1.0.0""#).unwrap();
    let pkg = ManualPackage::from_element(&doc.elements[0]).unwrap();

    assert_eq!(pkg.name, "myapp");
    assert_eq!(pkg.version, Some("1.0.0".to_string()));
}

// Test nested elements
struct Dependency {
    name: String,
    version: Option<String>,
}

impl FromOcl for Dependency {
    fn from_element(element: &Element) -> Result<Self, FromOclError> {
        let name = element
            .positional_attr(0)
            .ok_or_else(|| FromOclError::missing_positional(0))
            .and_then(|v| String::from_value(v))?;

        let version = element
            .named_attr("version")
            .map(|v| String::from_value(v))
            .transpose()?;

        Ok(Dependency { name, version })
    }
}

struct PackageWithDeps {
    name: String,
    dependencies: Vec<Dependency>,
}

impl FromOcl for PackageWithDeps {
    fn from_element(element: &Element) -> Result<Self, FromOclError> {
        let name = element
            .positional_attr(0)
            .ok_or_else(|| FromOclError::missing_positional(0))
            .and_then(|v| String::from_value(v))?;

        let dependencies = element
            .children_named("dependency")
            .map(Dependency::from_element)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(PackageWithDeps { name, dependencies })
    }
}

#[test]
fn test_nested_from_ocl() {
    let input = include_str!("fixtures/nested.ocl");
    let doc = parse(input).unwrap();

    let pkg = PackageWithDeps::from_element(&doc.elements[0]).unwrap();
    assert_eq!(pkg.name, "myapp");
    assert_eq!(pkg.dependencies.len(), 2);
    assert_eq!(pkg.dependencies[0].name, "tokio");
    assert_eq!(pkg.dependencies[0].version, Some("1.0".to_string()));
    assert_eq!(pkg.dependencies[1].name, "serde");
}
