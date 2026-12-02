//! The theme in the windows (STANDARD §8): the appearance of macOS that
//! System follows, the appearance of the parts the app cannot color, the
//! window font and the window titles drawn by the app.

use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSBox, NSBoxType,
    NSColor, NSFont, NSFontAttributeName, NSFontManager, NSFontTraitMask,
    NSForegroundColorAttributeName, NSLayoutConstraint, NSLayoutConstraintOrientation,
    NSLineBreakMode, NSTextAlignment, NSTextField, NSTitlePosition, NSView, NSWindow,
    NSWindowButton, NSWindowTitleVisibility,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSAttributedStringKey, NSDictionary,
    NSDistributedNotificationCenter, NSNotificationSuspensionBehavior, NSSize, NSString,
    NSUserDefaults,
};
use smv_core::settings::{Theme, ThemeValues, WindowFont};

use crate::settings_store;
use crate::util::{color, ns};

/// Global setting that holds `Dark` while macOS uses the dark appearance.
const INTERFACE_STYLE_KEY: &str = "AppleInterfaceStyle";
/// Posted to every app when the appearance of macOS changes.
const APPEARANCE_CHANGED: &str = "AppleInterfaceThemeChangedNotification";
/// Time for the setting to change before it is read again.
const APPEARANCE_DELAY: Duration = Duration::from_millis(100);

/// Whether macOS uses the dark appearance. The app sets an appearance of its
/// own, so the appearance of macOS is read from its setting.
pub fn system_is_dark() -> bool {
    NSUserDefaults::standardUserDefaults()
        .stringForKey(&ns(INTERFACE_STYLE_KEY))
        .is_some_and(|style| style.to_string().eq_ignore_ascii_case("dark"))
}

/// The values in use: System uses those of Light or Dark.
pub fn current_values() -> ThemeValues {
    settings_store::current()
        .effective_values(system_is_dark())
        .clone()
}

/// Gives the parts that the app cannot color the dark appearance of macOS on
/// a dark window background and the light appearance otherwise.
pub fn apply_appearance(mtm: MainThreadMarker, values: &ThemeValues) {
    let name = unsafe {
        if values.window_background.is_dark() {
            NSAppearanceNameDarkAqua
        } else {
            NSAppearanceNameAqua
        }
    };
    let appearance = NSAppearance::appearanceNamed(name);
    NSApplication::sharedApplication(mtm).setAppearance(appearance.as_deref());
}

/// Calls `smvSystemAppearanceChanged:` on `observer` when the appearance of
/// macOS changes, also while the app is not active (AppKit holds distributed
/// notifications back from inactive apps otherwise).
pub fn observe_system_appearance(observer: &AnyObject) {
    unsafe {
        NSDistributedNotificationCenter::defaultCenter()
            .addObserver_selector_name_object_suspensionBehavior(
                observer,
                sel!(smvSystemAppearanceChanged:),
                Some(&ns(APPEARANCE_CHANGED)),
                None,
                NSNotificationSuspensionBehavior::DeliverImmediately,
            );
    }
}

/// While System is chosen, the windows change with the appearance of macOS.
pub fn system_appearance_changed() {
    if settings_store::current().theme != Theme::System {
        return;
    }
    let when = DispatchTime::try_from(APPEARANCE_DELAY).unwrap_or(DispatchTime::NOW);
    let _ = DispatchQueue::main().after(when, || {
        if let Some(mtm) = MainThreadMarker::new() {
            settings_store::apply_everywhere(mtm);
        }
    });
}

/// The window font at `size` points, or at its own size.
pub fn window_font(
    mtm: MainThreadMarker,
    font: &WindowFont,
    size: Option<f64>,
    bold: bool,
) -> Retained<NSFont> {
    let size = size.unwrap_or(font.size);
    let system = || {
        if bold {
            NSFont::boldSystemFontOfSize(size)
        } else {
            NSFont::systemFontOfSize(size)
        }
    };
    let Some(family) = &font.family else {
        return system();
    };
    // AppKit weights: 5 is regular, 9 is bold.
    let (traits, weight) = if bold {
        (NSFontTraitMask::BoldFontMask, 9)
    } else {
        (NSFontTraitMask::empty(), 5)
    };
    NSFontManager::sharedFontManager(mtm)
        .fontWithFamily_traits_weight_size(&ns(family), traits, weight, size)
        .unwrap_or_else(system)
}

/// `title` in `color` and `font`, for the title of a standard control.
pub fn colored_title(title: &str, color: &NSColor, font: &NSFont) -> Retained<NSAttributedString> {
    let keys: [&NSAttributedStringKey; 2] =
        unsafe { [NSForegroundColorAttributeName, NSFontAttributeName] };
    let values: [&AnyObject; 2] = [color.as_ref(), font.as_ref()];
    let attributes = NSDictionary::from_slices(&keys, &values);
    unsafe {
        NSAttributedString::initWithString_attributes(
            NSAttributedString::alloc(),
            &ns(title),
            Some(&attributes),
        )
    }
}

/// A view that fills itself with one color.
pub fn color_box(mtm: MainThreadMarker) -> Retained<NSBox> {
    let view = NSBox::new(mtm);
    view.setBoxType(NSBoxType::Custom);
    view.setTitlePosition(NSTitlePosition::NoTitle);
    view.setBorderWidth(0.0);
    view.setContentViewMargins(NSSize::new(0.0, 0.0));
    view
}

/// Gives every label under `view` the color `text` and the font `font`.
pub fn style_labels(view: &NSView, text: &NSColor, font: &NSFont) {
    for subview in view.subviews().iter() {
        if let Some(field) = subview.downcast_ref::<NSTextField>()
            && !field.isEditable()
            && !field.isBezeled()
        {
            field.setTextColor(Some(text));
            field.setFont(Some(font));
        }
        style_labels(&subview, text, font);
    }
}

/// A window title drawn by the app, because macOS does not let an app choose
/// the color of a window title.
pub struct TitleLabel(Retained<NSTextField>);

impl TitleLabel {
    /// Hides the title drawn by macOS, lets the title bar show the window
    /// background and puts the label in the title bar.
    pub fn install(mtm: MainThreadMarker, window: &NSWindow) -> Option<Self> {
        window.setTitlebarAppearsTransparent(true);
        window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        let buttons: Vec<_> = [
            NSWindowButton::CloseButton,
            NSWindowButton::MiniaturizeButton,
            NSWindowButton::ZoomButton,
        ]
        .into_iter()
        .filter_map(|button| window.standardWindowButton(button))
        .collect();
        let (first, last) = (buttons.first()?, buttons.last()?);
        // The buttons lie in the title bar, which moves with them in full screen.
        let title_bar = unsafe { first.superview() }?;
        let label = NSTextField::labelWithString(&window.title(), mtm);
        label.setLineBreakMode(NSLineBreakMode::ByTruncatingMiddle);
        label.setAlignment(NSTextAlignment::Center);
        label.setTranslatesAutoresizingMaskIntoConstraints(false);
        label.setContentCompressionResistancePriority_forOrientation(
            250.0,
            NSLayoutConstraintOrientation::Horizontal,
        );
        title_bar.addSubview(&label);
        // Centered in the window, unless that would cover the buttons.
        let centered = label
            .centerXAnchor()
            .constraintEqualToAnchor(&title_bar.centerXAnchor());
        centered.setPriority(750.0);
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            centered,
            label
                .centerYAnchor()
                .constraintEqualToAnchor(&first.centerYAnchor()),
            label
                .leadingAnchor()
                .constraintGreaterThanOrEqualToAnchor_constant(&last.trailingAnchor(), 12.0),
            label
                .trailingAnchor()
                .constraintLessThanOrEqualToAnchor_constant(&title_bar.trailingAnchor(), -12.0),
        ]));
        Some(Self(label))
    }

    pub fn set_title(&self, title: &NSString) {
        self.0.setStringValue(title);
    }

    /// Draws the title in the window text color and the bold window font, at
    /// `size` points or at the size of the window font.
    pub fn apply(&self, mtm: MainThreadMarker, values: &ThemeValues, size: Option<f64>) {
        self.0.setTextColor(Some(&color(values.window_text)));
        self.0
            .setFont(Some(&window_font(mtm, &values.window_font, size, true)));
    }
}
