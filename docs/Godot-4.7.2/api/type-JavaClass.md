# JavaClass

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/JavaClass.xml)

Представляет класс из Java Native Interface.

Представляет класс из Java Native Interface. Возвращается из `JavaClassWrapper.wrap`.
**Примечание:** Этот класс работает только на Android. На любой другой платформе этот класс ничего не делает.
**Примечание:** Этот класс не следует путать с [JavaScriptObject](type-JavaScriptObject.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-40384569b168d4"></a>

### `get_java_class_name() → String`

[api.cpp, строка 90](../source/platform/375abb233eb9d5.html#f7) · [java_class_wrapper.cpp, строка 747](../source/platform/73fb30a60d4680.html#f3)

Модификаторы `const`

Возвращает имя класса Java.

<a id="entry-657ed2e63e1908"></a>

### `get_java_method_list() → Dictionary[]`

[api.cpp, строка 94](../source/platform/375abb233eb9d5.html#f8) · [java_class_wrapper.cpp, строка 751](../source/platform/73fb30a60d4680.html#f4)

Модификаторы `const`

Возвращает методы Java объекта и их сигнатуры в виде [Array](type-Array.md) словарей в том же формате, что и `Object.get_method_list`.

<a id="entry-ca0383b68fd207"></a>

### `get_java_parent_class() → JavaClass`

[api.cpp, строка 98](../source/platform/375abb233eb9d5.html#f9) · [java_class_wrapper.cpp, строка 818](../source/platform/73fb30a60d4680.html#f5)

Модификаторы `const`

Возвращает [JavaClass](type-JavaClass.md), представляющий родительский класс Java данного класса.

<a id="entry-77bc7099886c3d"></a>

### `has_java_method(method: StringName) → bool`

[api.cpp, строка 102](../source/platform/375abb233eb9d5.html#f10) · [java_class_wrapper.cpp, строка 838](../source/platform/73fb30a60d4680.html#f7)

Модификаторы `const`

Возвращает `true`, если заданное имя `method` существует в методах Java объекта.

## Реализация в исходниках

- [platform/android/api/api.cpp](../source/platform/375abb233eb9d5.html)
- [platform/android/api/java_class_wrapper.h](../source/platform/3635bdc044e2b6.html)
- [platform/android/java_class_wrapper.cpp](../source/platform/73fb30a60d4680.html)
