# JavaClassWrapper

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/JavaClassWrapper.xml)

Предоставляет доступ к собственному интерфейсу Java.

Синглтон JavaClassWrapper предоставляет способ для приложения Godot отправлять и получать данные через [Java Native Interface](https://developer.android.com/training/articles/perf-jni) (JNI).
**Примечание:** Этот синглтон доступен только в сборках Android.


```
var LocalDateTime = JavaClassWrapper.wrap("java.time.LocalDateTime")
var DateTimeFormatter = JavaClassWrapper.wrap("java.time.format.DateTimeFormatter")

var datetime = LocalDateTime.now()
var formatter = DateTimeFormatter.ofPattern("dd-MM-yyyy HH:mm:ss")

print(datetime.format(formatter))
```


**Предупреждение:** При вызове методов Java обязательно проверьте `JavaClassWrapper.get_exception`, чтобы проверить, не выдал ли метод исключение.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Integrating with Android APIs](../manual/tutorials/platform/android/javaclasswrapper_and_androidruntimeplugin.html)

## Методы

<a id="entry-c839a3c953a099"></a>

### `create_proxy(object: Object, interfaces: PackedStringArray) → JavaObject`

[api.cpp, строка 134](../source/platform/375abb233eb9d5.html#f18) · [java_class_wrapper.cpp, строка 1770](../source/platform/73fb30a60d4680.html#f22)

Создает [JavaObject](type-JavaObject.md), реализующий заданные интерфейсы Java, используя данный [Object](type-Object.md) в качестве реализации.
`object` должен содержать сигнатуры методов, соответствующие сигнатурам методов из переданных Java `interfaces`. Вызов методов из Java `interfaces` будет направлен к соответствующему методу `object`.


```
class PrintProxy:
	func println(content: String) -> void:
		print(content)

var print_proxy = PrintProxy.new()
var printer_object = JavaClassWrapper.create_proxy(print_proxy, ["android.util.Printer"])
printer_object.println("Hello Godot World!")
```


**Примечание:** Этот метод работает только на Android. На всех остальных платформах этот метод всегда будет возвращать `null`.

<a id="entry-7bf2e9bce1eeee"></a>

### `create_sam_callback(sam_interface: String, callable: Callable) → JavaObject`

[api.cpp, строка 130](../source/platform/375abb233eb9d5.html#f17) · [java_class_wrapper.cpp, строка 1736](../source/platform/73fb30a60d4680.html#f21)

Создает объект [JavaObject](type-JavaObject.md), реализующий интерфейс Java Single Abstract Method (SAM), используя объект Godot [Callable](type-Callable.md) в качестве реализации.
`sam_interface` **должен быть** интерфейсом Java SAM, то есть он должен иметь только один абстрактный метод для реализации.
`callable` должен обрабатывать те же типы параметров, что и метод интерфейса SAM, и должен предоставлять тот же тип возвращаемого значения. `callable` будет вызываться как обратный вызов, передавая аргументы из метода интерфейса Java SAM.


```
var cb = func (content: String) -> void:
	print(content)
var callback = JavaClassWrapper.create_sam_callback("android.util.Printer", cb)
callback.println("Hello Godot World!")
```


**Примечание:** Этот метод работает только на Android. На всех остальных платформах этот метод всегда будет возвращать `null`.

<a id="entry-bf74a1f6e53260"></a>

### `get_exception() → JavaObject`

[java_class_wrapper.h, строка 309](../source/platform/3635bdc044e2b6.html#f4)

Возвращает исключение Java из последнего вызова Java класса. Если исключения не было, то вернет `null`.
**Примечание:** Этот метод работает только на Android. На любой другой платформе этот метод всегда вернет `null`.

<a id="entry-b3a0b9082534ae"></a>

### `wrap(name: String) → JavaClass`

[java_class_wrapper.h, строка 302](../source/platform/3635bdc044e2b6.html#f3)

Оборачивает класс, определённый в Java, и возвращает его как тип [JavaClass](type-JavaClass.md) [Object](type-Object.md), с которым Godot может взаимодействовать.
При обёртке внутренних (вложенных) классов используйте `$` вместо `.` для их разделения. Например, `JavaClassWrapper.wrap("android.view.WindowManager$LayoutParams")` оборачивает класс **WindowManager.LayoutParams**.
**Примечание:** Чтобы вызвать конструктор, вызовите метод с тем же именем, что и у класса. Например:


```
var Intent = JavaClassWrapper.wrap("android.content.Intent")
var intent = Intent.Intent()
```


**Примечание:** Этот метод работает только на Android. На всех остальных платформах он ничего не делает и возвращает пустой [JavaClass](type-JavaClass.md).

## Реализация в исходниках

- [platform/android/api/api.cpp](../source/platform/375abb233eb9d5.html)
- [platform/android/api/java_class_wrapper.h](../source/platform/3635bdc044e2b6.html)
- [platform/android/java_class_wrapper.cpp](../source/platform/73fb30a60d4680.html)
