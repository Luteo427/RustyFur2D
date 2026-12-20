# ResourcePreloader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourcePreloader.xml)

Узел, используемый для предварительной загрузки подресурсов внутри сцены, прикинь.

Этот узел используется для предварительной загрузки подресурсов внутри сцены, поэтому, когда сцена загружена, все ресурсы готовы к использованию и могут быть извлечены из предварительного загрузчика. Вы можете добавить ресурсы с помощью вкладки ResourcePreloader, когда выбран узел.
GDScript имеет упрощенный встроенный метод `@GDScript.preload`, который можно использовать в большинстве ситуаций, оставляя использование [ResourcePreloader](type-ResourcePreloader.md) для более сложных сценариев.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-551ca8200d16af"></a>

### `add_resource(name: StringName, resource: Resource) → void`

[resource_preloader.cpp, строка 76](../source/scene/704772e227f1f7.html#f2)

Добавляет ресурс в предзагрузчик с указанным `name`. Если ресурс с указанным `name` уже существует, новый ресурс будет переименован в "`name` N", где N — это увеличивающееся число, начиная с 2.

<a id="entry-06784c92713b06"></a>

### `get_resource(name: StringName) → Resource`

[resource_preloader.cpp, строка 116](../source/scene/704772e227f1f7.html#f6)

Модификаторы `const`

Возвращает ресурс, связанный с `name`.

<a id="entry-30181ae54bb774"></a>

### `get_resource_list() → PackedStringArray`

[resource_preloader.cpp, строка 133](../source/scene/704772e227f1f7.html#f8)

Модификаторы `const`

Возвращает список ресурсов внутри предварительного загрузчика.

<a id="entry-615c2fcbf74b07"></a>

### `has_resource(name: StringName) → bool`

[resource_preloader.cpp, строка 112](../source/scene/704772e227f1f7.html#f5)

Модификаторы `const`

Возвращает `true`, если предварительный загрузчик содержит ресурс, связанный с `name`.

<a id="entry-3e9ad6d3e79b4f"></a>

### `remove_resource(name: StringName) → void`

[resource_preloader.cpp, строка 98](../source/scene/704772e227f1f7.html#f3)

Удаляет ресурс, связанный с `name`, из предварительного загрузчика.

<a id="entry-6c4c5ba7f9adb0"></a>

### `rename_resource(name: StringName, newname: StringName) → void`

[resource_preloader.cpp, строка 103](../source/scene/704772e227f1f7.html#f4)

Переименовывает ресурс внутри предварительного загрузчика с `name` на `newname`.

## Реализация в исходниках

- [scene/main/resource_preloader.cpp](../source/scene/704772e227f1f7.html)
