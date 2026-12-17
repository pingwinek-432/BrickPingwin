fn main() {
    slint_build::compile("ui/app.slint")
        .expect("Nie udało się skompilować interfejsu Slint");
}
