use qmetaobject::*;

const N: usize = 50 * 1024 * 1024;

#[derive(QObject)]
struct ChildItem {
    base: qt_base_class!(trait QObject),
    value: qt_property!(usize),
    fat: Vec<u8>,
}

fn counter() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);

    eprintln!("{:04} allocated", n);
    n
}

impl Default for ChildItem {
    fn default() -> ChildItem {
        ChildItem {
            base: Default::default(),
            value: counter(),
            fat: vec![1; N],
        }
    }
}

impl Drop for ChildItem {
    fn drop(&mut self) {
        eprintln!("{:04} dropped", self.value);
    }
}

#[derive(QGadget)]
struct Gadget {
    value: qt_property!(usize),
    fat: Vec<u8>,
}

impl Default for Gadget {
    fn default() -> Gadget {
        Gadget {
            value: counter(),
            fat: vec![1; N],
        }
    }
}

impl Clone for Gadget {
    fn clone(&self) -> Gadget {
        Gadget::default()
    }
}

impl Drop for Gadget {
    fn drop(&mut self) {
        eprintln!("{:04} dropped", self.value);
    }
}

#[derive(QObject, Default)]
struct Factory {
    base: qt_base_class!(trait QObject),
    create_qvariant: qt_method!(fn(&self) -> QVariant),

    drop_qvariant_list: qt_method!(fn(&self)),
    create_qvariant_list: qt_method!(fn(&self) -> QVariantList),

    property_string: qt_property!(String; NOTIFY property_changed WRITE set_property_string READ get_property_string),
    property_qvariant: qt_property!(QVariant; NOTIFY property_changed WRITE set_property_qvariant READ get_property_qvariant),
    property_qvariant_list: qt_property!(QVariantList; NOTIFY property_changed READ get_property_qvariant_list),
    property_gadget: qt_property!(Gadget; NOTIFY property_changed WRITE set_property_gadget READ get_property_gadget),
    property_changed: qt_signal!(),
}

impl Factory {
    fn create_qvariant(&self) -> QVariant {
        QVariant::from_qobject(ChildItem::default())
    }

    fn drop_qvariant_list(&self) {
        drop(vec![QVariant::from_qobject(ChildItem::default())].into_iter().collect::<QVariantList>());
    }

    fn create_qvariant_list(&self) -> QVariantList {
        [QVariant::from_qobject(ChildItem::default())].into_iter().collect::<QVariantList>()
    }

    fn get_property_string(&mut self) -> String {
        std::mem::replace(&mut self.property_string, String::from_utf8(vec![64; N]).unwrap())
    }

    fn set_property_string(&mut self, val: String) {
        self.property_string = val;
    }

    fn get_property_qvariant(&mut self) -> QVariant {
        self.create_qvariant()
    }

    fn set_property_qvariant(&mut self, val: QVariant) {
        self.property_qvariant = val;
    }

    fn get_property_qvariant_list(&mut self) -> QVariantList {
        self.create_qvariant_list()
    }

    fn get_property_gadget(&mut self) -> Gadget {
        std::mem::replace(&mut self.property_gadget, Gadget::default())
    }

    fn set_property_gadget(&mut self, val: Gadget) {
        self.property_gadget = val;
    }
}

fn main() {
    unsafe { std::env::set_var("QT_LOGGING_RULES", "qt.qml.gc.*.debug=true"); }

    let factory = std::ffi::CString::new("Factory").unwrap();
    qml_register_type::<Factory>(&factory, 1, 0, &factory);

    let mut engine = QmlEngine::new();

    engine.load_data(r#"
        import QtQuick 2.6
        import QtQuick.Window 2.0
        import Factory 1.0

        Window {
            visible: true
            property int n: 0;

            Text { id: counter }

            Factory {
                id: factory
            }

            Timer {
                interval: 100; running: true; repeat: true
                onTriggered: {
                  n += 1;
                  counter.text = n;
                  factory.create_qvariant()
                  //factory.drop_qvariant_list()
                  factory.create_qvariant_list()
                  factory.property_qvariant
                  factory.property_qvariant_list
                  factory.property_gadget
                  factory.property_string
                }
            }

            Timer {
                interval: 1000;
                running: true;
                repeat: true
                onTriggered: gc();
            }

            Timer {
                interval: 15000;
                running: true;
                repeat: false;
                onTriggered: Qt.quit();
            }
        }
    "#.into());

    engine.exec();
    eprintln!("GUI terminated.");
}
