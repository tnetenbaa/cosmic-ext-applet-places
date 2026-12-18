name := 'cosmic-applet-places'
appid := 'com.example.CosmicAppletPlaces'
prefix := env_var_or_default('PREFIX', '/usr')

build-release:
    cargo build --release

install: build-release
    install -Dm0755 target/release/{{name}} {{prefix}}/bin/{{name}}
    install -Dm0644 resources/{{appid}}.desktop {{prefix}}/share/applications/{{appid}}.desktop
    install -Dm0644 resources/{{appid}}.metainfo.xml {{prefix}}/share/metainfo/{{appid}}.metainfo.xml

install-user: build-release
    install -Dm0755 target/release/{{name}} ~/.local/bin/{{name}}
    install -Dm0644 resources/{{appid}}.desktop ~/.local/share/applications/{{appid}}.desktop
    install -Dm0644 resources/{{appid}}.metainfo.xml ~/.local/share/metainfo/{{appid}}.metainfo.xml
    @echo "Note: ensure ~/.local/bin is in PATH (or change Exec= in the .desktop file to the full path)."

uninstall:
    rm -f {{prefix}}/bin/{{name}}
    rm -f {{prefix}}/share/applications/{{appid}}.desktop
    rm -f {{prefix}}/share/metainfo/{{appid}}.metainfo.xml

uninstall-user:
    rm -f ~/.local/bin/{{name}}
    rm -f ~/.local/share/applications/{{appid}}.desktop
    rm -f ~/.local/share/metainfo/{{appid}}.metainfo.xml
