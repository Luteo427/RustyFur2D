# Skin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Skin.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e990a2ba30002d"></a>

### `add_bind(bone: int, pose: Transform3D) → void`

[skin.cpp, строка 43](../source/scene/bd7e455e8552a6.html#f1)

Добавляет привязку к индексу кости с указанным преобразованием позы.

<a id="entry-dfba1e3b432e9a"></a>

### `add_named_bind(name: String, pose: Transform3D) → void`

[skin.cpp, строка 50](../source/scene/bd7e455e8552a6.html#f2)

Добавляет привязку по имени кости с указанным преобразованием позы.

<a id="entry-97a3c3df2f3dd8"></a>

### `clear_binds() → void`

[skin.cpp, строка 79](../source/scene/bd7e455e8552a6.html#f6)

Удаляет все привязки ресурса Skin.

<a id="entry-cb0f8ffdca34dd"></a>

### `get_bind_bone(bind_index: int) → int`

[skin.h, строка 68](../source/scene/a750385027d2f8.html#f1)

Модификаторы `const`

Возвращает индекс кости для выбранной привязки.

<a id="entry-f4ef65e20aa059"></a>

### `get_bind_count() → int`

[skin.h, строка 59](../source/scene/a750385027d2f8.html#f0)

Модификаторы `const`

Возвращает количество привязок.

<a id="entry-68a0edde98c7d2"></a>

### `get_bind_name(bind_index: int) → StringName`

[skin.h, строка 73](../source/scene/a750385027d2f8.html#f2)

Модификаторы `const`

Возвращает имя кости для выбранной привязки.

<a id="entry-b6c17b1ba7120e"></a>

### `get_bind_pose(bind_index: int) → Transform3D`

[skin.h, строка 78](../source/scene/a750385027d2f8.html#f3)

Модификаторы `const`

Возвращает преобразование позы для выбранной привязки.

<a id="entry-57fd5a46e51201"></a>

### `set_bind_bone(bind_index: int, bone: int) → void`

[skin.cpp, строка 67](../source/scene/bd7e455e8552a6.html#f4)

Записывает индекс кости для выбранной привязки.

<a id="entry-66a5d6ff714a57"></a>

### `set_bind_count(bind_count: int) → void`

[skin.cpp, строка 35](../source/scene/bd7e455e8552a6.html#f0)

Изменяет число элементов в таблице привязок.

<a id="entry-554a97756f4003"></a>

### `set_bind_name(bind_index: int, name: StringName) → void`

[skin.cpp, строка 57](../source/scene/bd7e455e8552a6.html#f3)

Записывает имя кости для выбранной привязки.

<a id="entry-3a2747366f8c56"></a>

### `set_bind_pose(bind_index: int, pose: Transform3D) → void`

[skin.cpp, строка 73](../source/scene/bd7e455e8552a6.html#f5)

Записывает преобразование позы для выбранной привязки.

## Реализация в исходниках

- [scene/resources/3d/skin.cpp](../source/scene/bd7e455e8552a6.html)
- [scene/resources/3d/skin.h](../source/scene/a750385027d2f8.html)
