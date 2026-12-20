# JavaObject

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/JavaObject.xml)

Представляет объект из Java Native Interface.

Представляет объект из Java Native Interface. Он может быть возвращен из методов Java, вызываемых в [JavaClass](type-JavaClass.md) или других [JavaObject](type-JavaObject.md). См. пример в [JavaClassWrapper](type-JavaClassWrapper.md).
**Примечание:** Этот класс работает только на Android. На любой другой платформе этот класс ничего не делает.
**Примечание:** Этот класс не следует путать с [JavaScriptObject](type-JavaScriptObject.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-96071cd4acd5fe"></a>

### `get_java_class() → JavaClass`

[api.cpp, строка 116](../source/platform/375abb233eb9d5.html#f14) · [java_class_wrapper.cpp, строка 878](../source/platform/73fb30a60d4680.html#f11)

Модификаторы `const`

Возвращает [JavaClass](type-JavaClass.md), экземпляром которого является данный объект.

<a id="entry-77bc7099886c3d"></a>

### `has_java_method(method: StringName) → bool`

[api.cpp, строка 120](../source/platform/375abb233eb9d5.html#f15) · [java_class_wrapper.cpp, строка 889](../source/platform/73fb30a60d4680.html#f13)

Модификаторы `const`

Возвращает `true`, если заданное имя `method` существует в методах Java объекта.

## Реализация в исходниках

- [platform/android/api/api.cpp](../source/platform/375abb233eb9d5.html)
- [platform/android/api/java_class_wrapper.h](../source/platform/3635bdc044e2b6.html)
- [platform/android/java_class_wrapper.cpp](../source/platform/73fb30a60d4680.html)
