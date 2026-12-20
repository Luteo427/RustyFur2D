# AnimationLibrary

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationLibrary.xml)

Контейнер для ресурсов [Анимации].

Библиотека анимации хранит набор анимаций, доступных через ключи [StringName](type-StringName.md), для использования с узлами [AnimationPlayer](type-AnimationPlayer.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Animation tutorial index](../manual/tutorials/animation/index.html)

## Методы

<a id="entry-c8446af78c9eb2"></a>

### `add_animation(name: StringName, animation: Animation) → int`

[animation_library.cpp, строка 49](../source/scene/94bf40c4a7fa29.html#f3)

Перечисление результата `Error`

Добавляет `animation` в библиотеку, доступную по ключу `name`.

<a id="entry-c303d338259ce4"></a>

### `get_animation(name: StringName) → Animation`

[animation_library.cpp, строка 91](../source/scene/94bf40c4a7fa29.html#f7)

Модификаторы `const`

Возвращает [Animation](type-Animation.md) с ключом `name`. Если анимация не существует, возвращается `null` и регистрируется ошибка.

<a id="entry-c39b6f6cc25cd1"></a>

### `get_animation_list() → StringName[]`

[animation_library.cpp, строка 111](../source/scene/94bf40c4a7fa29.html#f10)

Модификаторы `const`

Возвращает ключи для [Animation](type-Animation.md), хранящихся в библиотеке.

<a id="entry-8c43c87ac87721"></a>

### `get_animation_list_size() → int`

[animation_library.cpp, строка 125](../source/scene/94bf40c4a7fa29.html#f11)

Модификаторы `const`

Возвращает количество ключей для [Animation](type-Animation.md), хранящихся в библиотеке.

<a id="entry-55e9d12e984542"></a>

### `has_animation(name: StringName) → bool`

[animation_library.cpp, строка 87](../source/scene/94bf40c4a7fa29.html#f6)

Модификаторы `const`

Возвращает `true`, если библиотека хранит [Animation](type-Animation.md) с `name` в качестве ключа.

<a id="entry-f591e2823470b0"></a>

### `remove_animation(name: StringName) → void`

[animation_library.cpp, строка 66](../source/scene/94bf40c4a7fa29.html#f4)

Удаляет [Animation](type-Animation.md) с ключом `name`.

<a id="entry-b574ea829ba5a0"></a>

### `rename_animation(name: StringName, newname: StringName) → void`

[animation_library.cpp, строка 75](../source/scene/94bf40c4a7fa29.html#f5)

Изменяет ключ [Animation](type-Animation.md), связанный с ключом `name`, на `newname`.

## Сигналы

<a id="entry-faacd7b86f9afd"></a>

### `animation_added(anim_name: StringName)`

Генерируется при добавлении [Animation](type-Animation.md) под ключом `anim_name`.

<a id="entry-e64b3d7694e3d5"></a>

### `animation_changed(anim_name: StringName)`

Сигнал генерируется при изменении одной из анимаций, например, при добавлении, перемещении или изменении траектории движения дорожек. `anim_name` — это ключ анимации, которая была изменена.
См. также `Resource.changed`, для которого этот сигнал выступает в качестве ретранслятора.

<a id="entry-00300f7898a84b"></a>

### `animation_removed(anim_name: StringName)`

Генерируется при удалении [Animation](type-Animation.md), хранящегося с ключом `anim_name`.

<a id="entry-8601397e53c287"></a>

### `animation_renamed(old_name: StringName, new_name: StringName)`

Генерируется при изменении ключа для [Animation](type-Animation.md) с `old_name` на `new_name`.

## Реализация в исходниках

- [scene/resources/animation_library.cpp](../source/scene/94bf40c4a7fa29.html)
