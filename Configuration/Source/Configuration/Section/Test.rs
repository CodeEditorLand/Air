//! # LibraryAir::Configuration::Section::Test: tests of the one configuration section table

#[test]
fn Declares_Every_Section_Row_Once() {
	let Expected: &[&str] = &[
		"grpc",
		"authentication",
		"updates",
		"downloader",
		"indexing",
		"logging",
		"performance",
	];

	assert_eq!(
		Sections,
		Expected,
		"the sections keep their declared order"
	);

	assert_eq!(Rows.len(), 33, "the table declares 33 section keys");

	for (Index, Row) in Rows.iter().enumerate() {
		assert!(Sections.contains(&Row.Section), "row section is declared");

		assert!(!Row.Key.is_empty(), "every row names a key");

		assert!(!Row.Field.is_empty(), "every row names its field");

		let Duplicate = Rows[..Index]
			.iter()
			.any(|Each| Each.Section == Row.Section && Each.Key == Row.Key);

		assert!(
			!Duplicate,
			"section `{}` key `{}` appears once",
			Row.Section, Row.Key
		);
	}

	let Counts: Vec<usize> = Sections
		.iter()
		.map(|Section| {
			Rows.iter().filter(|Each| Each.Section == *Section).count()
		})
		.collect();

	assert_eq!(Counts, vec![3, 4, 6, 5, 6, 5, 4], "key counts per section");

	let Kinds = [
		Kind::Bool,
		Kind::U32,
		Kind::U64,
		Kind::String,
		Kind::Secret_String,
		Kind::Optional_String,
		Kind::File_Types,
	];

	for Kind_Value in Kinds {
		assert!(
			Rows.iter().any(|Each| Each.Kind == Kind_Value),
			"the table exercises kind {Kind_Value:?}"
		);
	}

	let Secrets: Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.Kind == Kind::Secret_String)
		.map(|Each| Each.Key)
		.collect();

	assert_eq!(
		Secrets,
		vec!["credentials_path"],
		"only the credentials path is a secret row"
	);
}

#[test]
fn Serializes_Sections_With_Redaction() {
	let mut Config = AirConfig::default();

	Config.gRPC.BindAddress = "127.0.0.1:50053".to_string();

	Config.Authentication.CredentialsPath = "credentials.json".to_string();

	Config.Indexing.FileTypes =
		vec!["rs".to_string(), "md".to_string()];

	Config.Logging.FilePath = None;

	let Authentication = Get_Section(&Config, "authentication", true)
		.expect("the authentication section is declared");

	assert_eq!(
		Authentication.get("credentials_path").map(String::as_str),
		Some("***REDACTED***"),
		"the gRPC view masks the credentials path"
	);

	let Enabled = Config.Authentication.Enabled.to_string();

	assert_eq!(
		Authentication.get("enabled").map(String::as_str),
		Some(Enabled.as_str()),
		"the enabled flag serializes as its boolean string"
	);

	let Unredacted = Get_Section(&Config, "authentication", false)
		.expect("the authentication section is declared");

	assert_eq!(
		Unredacted.get("credentials_path").map(String::as_str),
		Some("credentials.json"),
		"the CLI reload view keeps the real credentials path"
	);

	let Grpc = Get_Section(&Config, "grpc", true)
		.expect("the gRPC section is declared");

	assert_eq!(
		Grpc.get("bind_address").map(String::as_str),
		Some("127.0.0.1:50053")
	);

	let MaxConnections = Config.gRPC.MaxConnections.to_string();

	assert_eq!(
		Grpc.get("max_connections").map(String::as_str),
		Some(MaxConnections.as_str())
	);

	let Indexing = Get_Section(&Config, "indexing", false)
		.expect("the indexing section is declared");

	assert_eq!(
		Indexing.get("file_types").map(String::as_str),
		Some("rs,md"),
		"file types serialize comma-joined"
	);

	let Logging = Get_Section(&Config, "logging", false)
		.expect("the logging section is declared");

	assert_eq!(
		Logging.get("file_path").map(String::as_str),
		Some(""),
		"an absent optional path serializes as the empty string"
	);

	assert!(
		Get_Section(&Config, "missing", false).is_none(),
		"an undeclared section has no map"
	);

	assert!(
		Get_Section(&Config, "", false).is_none(),
		"the empty section has no map"
	);

	let All = All_Sections(&Config);

	assert_eq!(All.len(), Sections.len(), "every section is serialized");

	let Names: Vec<&str> = All.iter().map(|Each| Each.0).collect();

	assert_eq!(Names.as_slice(), Sections, "sections keep their order");

	for (_, Map) in &All {
		assert!(
			Map.get("_grpc_enabled").is_none(),
			"the table never adds the gRPC marker"
		);
	}

	let Auth_All = All
		.iter()
		.find(|Each| Each.0 == "authentication")
		.map(|Each| &Each.1)
		.expect("the authentication section is serialized");

	assert_eq!(
		Auth_All.get("credentials_path").map(String::as_str),
		Some("credentials.json"),
		"all-sections serialization is unredacted"
	);
}

#[test]
fn Applies_Every_Value_Kind() {
	let mut Config = AirConfig::default();

	let mut Grpc = BBTreeMap::new();

	Grpc.insert("bind_address".to_string(), "127.0.0.1:6000".to_string());

	Grpc.insert("max_connections".to_string(), "12".to_string());

	Grpc.insert("request_timeout_secs".to_string(), "30".to_string());

	Apply(&mut Config, "grpc", &Grpc).expect("the gRPC section applies");

	assert_eq!(Config.gRPC.BindAddress, "127.0.0.1:6000");

	assert_eq!(Config.gRPC.MaxConnections, 12);

	assert_eq!(Config.gRPC.RequestTimeoutSecs, 30);

	let mut Authentication = BBTreeMap::new();

	Authentication.insert("enabled".to_string(), "false".to_string());

	Authentication.insert("credentials_path".to_string(), "next.json".to_string());

	Authentication.insert("token_expiration_hours".to_string(), "5".to_string());

	Authentication.insert("max_sessions".to_string(), "7".to_string());

	Apply(&mut Config, "authentication", &Authentication)
		.expect("the authentication section applies");

	assert!(!Config.Authentication.Enabled);

	assert_eq!(Config.Authentication.CredentialsPath, "next.json");

	assert_eq!(Config.Authentication.TokenExpirationHours, 5);

	assert_eq!(Config.Authentication.MaxSessions, 7);

	let mut Indexing = BBTreeMap::new();

	Indexing.insert("file_types".to_string(), " rs, ,md ".to_string());

	Indexing.insert("max_file_size_mb".to_string(), "4".to_string());

	Apply(&mut Config, "indexing", &Indexing).expect("the indexing section applies");

	assert_eq!(
		Config.Indexing.FileTypes,
		vec!["rs".to_string(), "md".to_string()],
		"file types split on commas and drop empty entries"
	);

	assert_eq!(Config.Indexing.MaxFileSizeMb, 4);

	let mut Logging = BBTreeMap::new();

	Logging.insert("file_path".to_string(), "air.log".to_string());

	Apply(&mut Config, "logging", &Logging).expect("the logging section applies");

	assert_eq!(Config.Logging.FilePath.as_deref(), Some("air.log"));

	let mut Clear = BBTreeMap::new();

	Clear.insert("file_path".to_string(), String::new());

	Apply(&mut Config, "logging", &Clear).expect("the logging section applies");

	assert_eq!(Config.Logging.FilePath, None, "an empty value clears the path");

	let mut Performance = BBTreeMap::new();

	Performance.insert("background_task_interval_secs".to_string(), "45".to_string());

	Apply(&mut Config, "performance", &Performance)
		.expect("the performance section applies");

	assert_eq!(Config.Performance.BackgroundTaskIntervalSecs, 45);
}

#[test]
fn Refuses_Unknown_Sections_Keys_And_Malformed_Values() {
	let mut Config = AirConfig::default();

	let mut Unknown_Section_Updates = BBTreeMap::new();

	Unknown_Section_Updates.insert("enabled".to_string(), "true".to_string());

	assert_eq!(
		Error(Apply(&mut Config, "missing", &Unknown_Section_Updates)),
		"Unknown configuration section: missing"
	);

	assert!(
		Apply(&mut Config, "missing", &BBTreeMap::new()).is_ok(),
		"an unknown section with no updates applies nothing"
	);

	let mut Unknown_Key_Updates = BBTreeMap::new();

	Unknown_Key_Updates.insert("bogus".to_string(), "1".to_string());

	assert_eq!(
		Error(Apply(&mut Config, "grpc", &Unknown_Key_Updates)),
		"Unknown configuration key 'bogus' for section 'grpc'"
	);

	let mut Bad_Bool = BBTreeMap::new();

	Bad_Bool.insert("enabled".to_string(), "maybe".to_string());

	assert_eq!(
		Error(Apply(&mut Config, "authentication", &Bad_Bool)),
		"Invalid boolean value 'maybe' for 'enabled'"
	);

	let mut Bad_U32 = BBTreeMap::new();

	Bad_U32.insert("max_connections".to_string(), "nope".to_string());

	let Message = Error(Apply(&mut Config, "grpc", &Bad_U32));

	assert!(
		Message.starts_with("Invalid integer value 'nope' for 'max_connections': "),
		"unexpected integer refusal: {Message}"
	);

	let mut Bad_U64 = BBTreeMap::new();

	Bad_U64.insert("request_timeout_secs".to_string(), "nope".to_string());

	let Message = Error(Apply(&mut Config, "grpc", &Bad_U64));

	assert!(
		Message.starts_with("Invalid integer value 'nope' for 'request_timeout_secs': "),
		"unexpected integer refusal: {Message}"
	);

	let mut Empty_Types = BBTreeMap::new();

	Empty_Types.insert("file_types".to_string(), " , , ".to_string());

	assert_eq!(
		Error(Apply(&mut Config, "indexing", &Empty_Types)),
		"Invalid value for 'file_types': at least one file type is required"
	);
}

#[test]
fn Recognises_Declared_Sections_Only() {
	for &Section in Sections {
		assert!(
			Is_Section(Section),
			"declared section `{Section}` is recognised"
		);
	}

	assert!(!Is_Section(""), "an empty section is not declared");

	assert!(
		!Is_Section("connections"),
		"a health service name is not a configuration section"
	);

	assert!(!Is_Section("GRPC"), "the section match is case-sensitive");
}

#[test]
fn Parses_Values_And_Builds_Errors_With_Exact_Messages() {
	assert_eq!(Parse_Bool("enabled", "yes").ok(), Some(true));

	assert_eq!(Parse_Bool("enabled", "off").ok(), Some(false));

	assert_eq!(Parse_U32("max_connections", "42").ok(), Some(42));

	assert_eq!(Parse_U64("request_timeout_secs", "42").ok(), Some(42));

	assert!(Parse_Bool("enabled", "maybe").is_err());

	assert!(Parse_U32("max_connections", "nope").is_err());

	assert!(Parse_U64("request_timeout_secs", "nope").is_err());

	assert_eq!(
		Error(Err(Unknown_Key("grpc", "bogus"))),
		"Unknown configuration key 'bogus' for section 'grpc'"
	);

	assert_eq!(
		Error(Err(Unknown_Section("missing"))),
		"Unknown configuration section: missing"
	);
}

fn Error(Outcome: Result<()>) -> String {
	match Outcome {
		Err(AirError::Configuration(Message)) => Message,

		_ => panic!("expected a configuration refusal"),
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		Section::{
			All_Sections, Apply, Get_Section, Is_Section, Kind, Parse_Bool,
			Parse_U32, Parse_U64, Rows, Sections, Unknown_Key, Unknown_Section,
		},
	},
	Result,
};
