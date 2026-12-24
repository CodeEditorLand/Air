use std::path::PathBuf;
use crate::Result;
use crate::Indexing::Process::ProcessContent::Detect::DetectMIMETypeFromContent::Fn as DetectMIMETypeFromContent;

/// Return a MIME type from the file's final extension, falling back to
/// content magic numbers and `application/octet-stream`.
pub fn Fn(file_path:&PathBuf, content:&[u8]) -> String {
	match file_path.extension() {
		Some(Extension) => {
			Compositional::Lookup! {
				Match: Extension.to_string_lossy().to_lowercase().as_str(),

				Rows: {
					"rs" => "text/x-rust".to_string(),

					"ts" => "text/x-typescript".to_string(),

					"tsx" => "text/typescript-jsx".to_string(),

					"js" => "text/javascript".to_string(),

					"jsx" => "text/javascript-jsx".to_string(),

					"mjs" => "text/javascript".to_string(),

					"cjs" => "text/javascript".to_string(),

					"json" => "application/json".to_string(),

					"jsonc" => "application/json+comments".to_string(),

					"toml" => "text/x-toml".to_string(),

					"yaml" | "yml" => "text/x-yaml".to_string(),

					"md" => "text/markdown".to_string(),

					"mdx" => "text/markdown-jsx".to_string(),

					"txt" => "text/plain".to_string(),

					"html" | "htm" => "text/html".to_string(),

					"css" => "text/css".to_string(),

					"scss" => "text/x-scss".to_string(),

					"sass" => "text/x-sass".to_string(),

					"less" => "text/x-less".to_string(),

					"xml" => "application/xml".to_string(),

					"py" => "text/x-python".to_string(),

					"java" => "text/x-java".to_string(),

					"go" => "text/x-go".to_string(),

					"sh" => "text/x-shellscript".to_string(),

					"bash" => "text/x-shellscript".to_string(),

					"zsh" => "text/x-shellscript".to_string(),

					"fish" => "text/x-shellscript".to_string(),

					"rb" => "text/x-ruby".to_string(),

					"php" => "text/x-php".to_string(),

					"swift" => "text/x-swift".to_string(),

					"kt" | "kts" => "text/x-kotlin".to_string(),

					"scala" => "text/x-scala".to_string(),

					"cs" => "text/x-csharp".to_string(),

					"vb" => "text/x-vbnet".to_string(),

					"f#" => "text/x-fsharp".to_string(),

					"r" => "text/x-r".to_string(),

					"lua" => "text/x-lua".to_string(),

					"pl" => "text/x-perl".to_string(),

					"ps1" => "text/x-powershell".to_string(),

					"sql" => "text/x-sql".to_string(),

					"graphql" | "gql" => "application/graphql".to_string(),

					"graphqls" => "application/graphql".to_string(),

					"proto" => "text/x-protobuf".to_string(),

					"wasm" => "application/wasm".to_string(),

					"wat" => "text/x-wat".to_string(),

					"lock" => "application/json".to_string(),

					"graphqlconfig" => "application/json".to_string(),

					"graphqlrc" => "application/json".to_string(),

					"graphqlconfig.yaml" | "graphqlrc.yaml" => "text/x-yaml".to_string(),

					"graphqlrc.yml" => "text/x-yaml".to_string(),

					"graphqlconfig.json" | "graphqlrc.json" => "application/json".to_string(),

					"graphqlconfig.js" | "graphqlrc.js" => "text/javascript".to_string(),

					"graphqlconfig.ts" | "graphqlrc.ts" => "text/x-typescript".to_string(),

					"graphqlconfig.toml" | "graphqlrc.toml" => "text/x-toml".to_string(),
				},

				Fallback: DetectMIMETypeFromContent(content),
			}
		},

		None => {
			// No extension, try content-based detection
			DetectMIMETypeFromContent(content)
		},
	}
}
