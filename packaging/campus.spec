Name: bjtu-mcp
Version: @VERSION@
Release: 1
Summary: BJTU campus CLI, TUI and local MCP server
Conflicts: campus-bjtu
License: MIT
Source0: campus-files.tar.gz
BuildArch: x86_64
AutoReqProv: no
%global _build_id_links none
# Cargo already stripped this static executable. Keep the exact tested bytes.
%global __strip /bin/true
%description
Linux-native BJTU self-service CLI with an offline SQLite cache.
%prep
%build
%install
mkdir -p %{buildroot}
tar -xzf %{SOURCE0} -C %{buildroot}
%files
/usr/bin/campus
/usr/share/bash-completion/completions/campus
/usr/share/zsh/site-functions/_campus
/usr/share/fish/vendor_completions.d/campus.fish
/usr/share/doc/bjtu-mcp/
/usr/share/man/man1/campus.1*
