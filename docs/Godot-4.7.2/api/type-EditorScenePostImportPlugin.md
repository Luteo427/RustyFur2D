# EditorScenePostImportPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorScenePostImportPlugin.xml)

Плагин для управления и изменения процесса импорта сцены.

Этот тип плагина существует для изменения процесса импорта сцен, позволяя изменять содержимое, а также добавлять параметры импортера на каждом этапе процесса.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-cadab44ddd17b8"></a>

### `_get_import_options(path: String) → void`

Модификаторы `virtual`

Переопределить, чтобы добавить общие параметры импорта. Они появятся в главном доке импорта в редакторе. Добавить параметры через `add_import_option` и `add_import_option_advanced`.

<a id="entry-506f6d4b8fa010"></a>

### `_get_internal_import_options(category: int) → void`

Модификаторы `virtual`

Переопределить, чтобы добавить внутренние параметры импорта. Они появятся в диалоговом окне импорта 3D-сцены. Добавьте параметры через `add_import_option` и `add_import_option_advanced`.

<a id="entry-06d074a51dcc39"></a>

### `_get_internal_option_update_view_required(category: int, option: String) → Variant`

Модификаторы `virtual const`

Следует вернуть `true`, если 3D-вид диалогового окна импорта необходимо обновить при изменении заданной опции.

<a id="entry-f974d1eaeda819"></a>

### `_get_internal_option_visibility(category: int, for_animation: bool, option: String) → Variant`

Модификаторы `virtual const`

Должен возвращать `true` для отображения заданной опции, `false` для скрытия заданной опции или `null` для игнорирования.

<a id="entry-b492c2484e99e4"></a>

### `_get_option_visibility(path: String, for_animation: bool, option: String) → Variant`

Модификаторы `virtual const`

Должен возвращать `true` для отображения заданной опции, `false` для скрытия заданной опции или `null` для игнорирования.

<a id="entry-2f8c56fd64a81f"></a>

### `_internal_process(category: int, base_node: Node, node: Node, resource: Resource) → void`

Модификаторы `virtual`

Обработка определенного узла или ресурса для заданной категории.

<a id="entry-66db26d4e574b3"></a>

### `_post_process(scene: Node) → void`

Модификаторы `virtual`

Постобработка сцены. Эта функция вызывается после настройки финальной сцены.

<a id="entry-371a577b4f6afe"></a>

### `_pre_process(scene: Node) → void`

Модификаторы `virtual`

Предварительная обработка сцены. Эта функция вызывается сразу после того, как загрузчик формата сцены загрузил сцену, и никаких изменений не было внесено.
Предварительная обработка может использоваться для настройки внутренних параметров импорта в ключах `"nodes"`, `"meshes"`, `"animations"` или `"materials"` внутри `get_option_value("_subresources")`.

<a id="entry-2d2b05aff4afa9"></a>

### `add_import_option(name: String, value: Variant) → void`

[resource_importer_scene.cpp, строка 160](../source/editor/8fa1a77ba17c87.html#f12)

Добавьте определенную опцию импорта (только имя и значение по умолчанию). Эту функцию можно вызвать только из `_get_import_options` и `_get_internal_import_options`.

<a id="entry-ec11d25f459ffe"></a>

### `add_import_option_advanced(type: int, name: String, default_value: Variant, hint: int = 0, hint_string: String = "", usage_flags: int = 6) → void`

[resource_importer_scene.cpp, строка 164](../source/editor/8fa1a77ba17c87.html#f13)

Аргумент `type` · Перечисление `Variant.Type`

Аргумент `hint` · Перечисление `PropertyHint`

Добавить конкретную опцию импорта. Эту функцию можно вызвать только из `_get_import_options` и `_get_internal_import_options`.

<a id="entry-58693c1493b0d4"></a>

### `get_option_value(name: StringName) → Variant`

[resource_importer_scene.cpp, строка 148](../source/editor/8fa1a77ba17c87.html#f11)

Модификаторы `const`

Запросить значение параметра. Эту функцию можно вызвать только из тех, кто запрашивает видимость или обработку.

## Константы и перечисления

<a id="entry-7b7f1bfa5accda"></a>

### `INTERNAL_IMPORT_CATEGORY_NODE`

Значение `0` · Перечисление `InternalImportCategory`

Выбирает категорию объектов NODE для внутреннего этапа постобработки импорта сцены.

<a id="entry-ac4149febd67b2"></a>

### `INTERNAL_IMPORT_CATEGORY_MESH_3D_NODE`

Значение `1` · Перечисление `InternalImportCategory`

Выбирает категорию объектов MESH_3D_NODE для внутреннего этапа постобработки импорта сцены.

<a id="entry-101ccf5b073a33"></a>

### `INTERNAL_IMPORT_CATEGORY_MESH`

Значение `2` · Перечисление `InternalImportCategory`

Выбирает категорию объектов MESH для внутреннего этапа постобработки импорта сцены.

<a id="entry-5e72f485c9af16"></a>

### `INTERNAL_IMPORT_CATEGORY_MATERIAL`

Значение `3` · Перечисление `InternalImportCategory`

Выбирает категорию объектов MATERIAL для внутреннего этапа постобработки импорта сцены.

<a id="entry-355091815a87e5"></a>

### `INTERNAL_IMPORT_CATEGORY_ANIMATION`

Значение `4` · Перечисление `InternalImportCategory`

Выбирает категорию объектов ANIMATION для внутреннего этапа постобработки импорта сцены.

<a id="entry-09852a05b5dae6"></a>

### `INTERNAL_IMPORT_CATEGORY_ANIMATION_NODE`

Значение `5` · Перечисление `InternalImportCategory`

Выбирает категорию объектов ANIMATION_NODE для внутреннего этапа постобработки импорта сцены.

<a id="entry-6b58cd7e5b5089"></a>

### `INTERNAL_IMPORT_CATEGORY_SKELETON_3D_NODE`

Значение `6` · Перечисление `InternalImportCategory`

Выбирает категорию объектов SKELETON_3D_NODE для внутреннего этапа постобработки импорта сцены.

<a id="entry-04540538c872b6"></a>

### `INTERNAL_IMPORT_CATEGORY_MAX`

Значение `7` · Перечисление `InternalImportCategory`

Верхняя граница перечисления, используемая при проверке или обходе значений.

## Реализация в исходниках

- [editor/import/3d/resource_importer_scene.cpp](../source/editor/8fa1a77ba17c87.html)
