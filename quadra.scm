(define-module (quadra)
  #:use-module (guix packages)
  #:use-module (guix download)
  #:use-module (guix build-system cargo)
  #:use-module (guix gexp)
  #:use-module (guix import crate)
  #:use-module (gnu packages gnome)
  #:use-module (nongnu packages nvidia)
  #:use-module (gnu packages gtk)
  #:use-module (gnu packages gl)
  #:use-module (gnu packages pkg-config)
  #:use-module (gnu packages glib)
  #:use-module (gnu packages webkit)
  #:use-module (gnu packages autotools)
  #:use-module (guix licenses))

(define %cargo-lock
  (search-path %load-path "Cargo.lock"))

(define-public libadwaita-1.9
  (package
    (inherit libadwaita)
    (version "1.9.4")
    (source (origin
      (method url-fetch)
      (uri (string-append "mirror://gnome/sources/libadwaita/1.9/"
                          "libadwaita-" version ".tar.xz"))
      (sha256
       (base32 "1vk287x2ph83fxil36sx2a6hxllwg0hnhvgrrn9w4gblxr9k9azm"))))))

(define-public quadra
  (package
   (name "quadra")
   (version "0.54.0")
   (source (origin
            (method url-fetch)
            (uri (string-append
                  "https://github.com/QuadraHQ/Quadra/archive/refs/tags/v"
                  version ".tar.gz"))
            (sha256
             (base32 "0sal9vx9y7n00f9zyg9ac04k4ch3dhyr8754ky12my3bgrhj4hxw"))))
   (build-system cargo-build-system)
   (arguments
    (list #:install-source? #f
          #:phases
#~(modify-phases %standard-phases
    (replace 'install
      (lambda _
        (invoke "cargo" "install" "--path" "." "--root" #$output)
        (wrap-program (string-append #$output "/bin/quadra")
          `("PATH" ":" prefix
             (,(string-append #$(this-package-input "dbus") "/bin")))
          `("GTK_A11Y" = ("none"))
          `("VK_DRIVER_FILES" =
             (,(string-append #$(this-package-input "mesa")
                            "/share/vulkan/icd.d")))))))))
   (native-inputs (list pkg-config))
   (inputs (append (cargo-inputs-from-lockfile %cargo-lock)
                   (list gtk
                         mesa
                         dbus
                         libadwaita-1.9
                         glib
                         gdk-pixbuf
                         pango
                         cairo
                         graphene
                         libsoup
                         webkitgtk)))
   (description "A bootstrapper for the macOS Roblox Player & Studio client, running on Linux through Rosemary.")
   (synopsis "Rosemary Linux Roblox client")
   (home-page "quadrahq.org")
   (license gpl3))) 

quadra
