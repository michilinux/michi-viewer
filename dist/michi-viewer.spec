# Packages a binary already built and staged by dist/stage.sh; see dist/package/rpm.sh
%global debug_package %{nil}
%global __strip /bin/true

Name:       michi-viewer
Version:    %{pkgversion}
Release:    1
Summary:    Image viewer
License:    MIT
URL:        https://github.com/michilinux/michi-viewer
BuildArch:  x86_64
AutoReqProv: no
Requires:   libwayland-client, libxkbcommon, libxkbcommon-x11, libX11, libX11-xcb, libxcb, libXcursor, libXi, fontconfig, hicolor-icon-theme

%description
A light, fast image viewer, themed with Michi Carbonfox. It draws on the CPU and needs no
GPU drivers.

%install
mkdir -p %{buildroot}
cp -a %{stagedir}/. %{buildroot}/

%files
/usr/bin/michi-viewer
/usr/share/applications/io.github.michilinux.MichiViewer.desktop
/usr/share/metainfo/io.github.michilinux.MichiViewer.metainfo.xml
/usr/share/icons/hicolor/scalable/apps/io.github.michilinux.MichiViewer.svg
/usr/share/icons/hicolor/symbolic/apps/io.github.michilinux.MichiViewer-symbolic.svg
/usr/share/licenses/michi-viewer/LICENSE
/usr/share/doc/michi-viewer/README.md
