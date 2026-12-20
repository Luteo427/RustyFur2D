# JNISingleton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/JNISingleton.xml)

Синглтон, который связывает движок с плагинами Android для взаимодействия с собственным кодом Android.

JNISingleton реализован только в экспорте Android. Он используется для вызова методов и подключения сигналов из плагина Android, написанного на Java или Kotlin. Методы и сигналы можно вызывать и подключать к JNISingleton, как если бы это был Node. Для получения дополнительной информации см. [Java Native Interface - Wikipedia](https://en.wikipedia.org/wiki/Java_Native_Interface).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Creating Android plugins](../manual/tutorials/platform/android/android_plugin.html#doc-android-plugin)

## Методы

<a id="entry-77bc7099886c3d"></a>

### `has_java_method(method: StringName) → bool`

[jni_singleton.h, строка 60](../source/platform/5e64c88bf26857.html#f1)

Модификаторы `const`

Возвращает `true`, если заданное имя `method` существует в методах Java объекта JNISingleton.

## Реализация в исходниках

- [platform/android/api/jni_singleton.cpp](../source/platform/439fecccb4875e.html)
- [platform/android/api/jni_singleton.h](../source/platform/5e64c88bf26857.html)
