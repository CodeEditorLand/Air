//! # LibraryAir::Indexing::Process::ProcessContent::Detect::DetectLanguage: return a language name from the file extension, or from the shebang when the path has no extension

/// Return a language name from the file extension, or from the shebang when
/// the path has no extension.
pub fn Fn(file_path: &PathBuf) -> Option<String> {
	match file_path.extension() {
		Some(Extension) => {
			return Some(Compositional::Lookup! {
				Match: Extension.to_string_lossy().to_lowercase().as_str(),

				Rows: {
					"rs" => "rust",

					"ts" | "tsx" => "typescript",

					"js" | "jsx" | "mjs" | "cjs" => "javascript",

					"json" | "jsonc" | "graphqlconfig" | "graphqlrc" | "lock" => "json",

					"toml" | "graphqlconfig.toml" | "graphqlrc.toml" => "toml",

					"yaml" | "yml" | "graphqlconfig.yaml" | "graphqlrc.yaml" | "graphqlrc.yml" => "yaml",

					"md" | "mdx" => "markdown",

					"txt" => "plaintext",

					"html" | "htm" => "html",

					"css" => "css",

					"scss" => "scss",

					"sass" => "sass",

					"less" => "less",

					"xml" => "xml",

					"py" => "python",

					"java" => "java",

					"go" => "go",

					"sh" | "bash" => "shellscript",

					"zsh" => "shellscript",

					"fish" => "fish",

					"rb" => "ruby",

					"php" => "php",

					"swift" => "swift",

					"kt" | "kts" => "kotlin",

					"scala" => "scala",

					"cpp" | "cc" | "cxx" | "hpp" | "hxx" => "cpp",

					"c" | "h" => "c",

					"cs" => "csharp",

					"vb" => "vb",

					"f#" | "fs" | "fsi" | "fsx" => "fsharp",

					"r" | "rmd" => "r",

					"jl" => "julia",

					"lua" => "lua",

					"pl" => "perl",

					"ps1" | "psm1" | "psd1" => "powershell",

					"sql" => "sql",

					"graphql" | "gql" | "graphqls" => "graphql",

					"proto" => "protobuf",

					"wasm" => "wasm",

					"wat" => "wat",

					"clj" | "cljs" | "cljc" | "edn" => "clojure",

					"hs" | "lhs" => "haskell",

					"erl" | "hrl" => "erlang",

					"ex" | "exs" => "elixir",

					"dart" => "dart",

					"nim" => "nim",

					"v" => "v",

					"zig" => "zig",

					"odin" => "odin",

					"mojo" => "mojo",
				},

				Fallback: return None,
			}.to_string());
		},

		None => {},
	}

	// Try to detect from shebang
	Compositional::Ladder! {
		Miss: return None,

		Steps: {
			content = Result: std::fs::read_to_string(file_path),

			first_line = Option: content.lines().next(),
		},

		Then: {
			if first_line.starts_with("#!") {
				let shebang_path =
					first_line.split_whitespace().nth(1).unwrap_or("");

				let lang = Compositional::Lookup! {
					Match: shebang_path.rsplit('/').next().unwrap_or(""),

					Rows: {
						"bash" => "shellscript",

						"sh" => "shellscript",

						"zsh" => "shellscript",

						"fish" => "fish",

						"python" | "python2" | "python3" => "python",

						"node" => "javascript",

						"ruby" => "ruby",

						"perl" => "perl",

						"php" => "php",

						"lua" => "lua",

						"r" | "Rscript" => "r",

						"julia" => "julia",

						"rust" | "rustc" => "rust",

						"go" => "go",

						"java" => "java",

						"scala" | "scalac" => "scala",

						"kotlin" | "kotlinc" => "kotlin",

						"swift" => "swift",
					},

					Fallback: return None,
				};

				return Some(lang.to_string());
			}
		},
	}

	None
}

use std::path::PathBuf;

use crate::Result;
