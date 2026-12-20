# EditorSceneFormatImporter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorSceneFormatImporter.xml)

Импортирует сцены из сторонних 3D-файлов.

[EditorSceneFormatImporter](type-EditorSceneFormatImporter.md) позволяет определить скрипт импортера для стороннего 3D-формата.
Чтобы использовать [EditorSceneFormatImporter](type-EditorSceneFormatImporter.md), сначала зарегистрируйте его с помощью метода `EditorPlugin.add_scene_format_importer_plugin`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-39652483675e3e"></a>

### `_get_extensions() → PackedStringArray`

Модификаторы `virtual required const`

Верните поддерживаемые расширения файлов для этого импортера сцен.

<a id="entry-cadab44ddd17b8"></a>

### `_get_import_options(path: String) → void`

Модификаторы `virtual`

Переопределите, чтобы добавить общие параметры импорта. Они появятся в главном доке импорта в редакторе. Добавьте параметры с помощью `add_import_option` и `add_import_option_advanced`.
**Примечание:** Все экземпляры [EditorSceneFormatImporter](type-EditorSceneFormatImporter.md) и [EditorScenePostImportPlugin](type-EditorScenePostImportPlugin.md) добавят параметры для всех файлов. Рекомендуется проверять расширение файла, если `path` непустой.
Когда пользователь редактирует настройки проекта, `path` будет пустым. Рекомендуется добавлять все параметры, если `path` пустой, чтобы пользователь мог настраивать параметры импорта по умолчанию.

<a id="entry-b492c2484e99e4"></a>

### `_get_option_visibility(path: String, for_animation: bool, option: String) → Variant`

Модификаторы `virtual const`

Должен возвращать `true` для отображения заданной опции, `false` для скрытия заданной опции или `null` для игнорирования.

<a id="entry-fcdcced33658fd"></a>

### `_import_scene(path: String, flags: int, options: Dictionary) → Object`

Модификаторы `virtual required`

Выполните здесь основную часть логики импорта сцены, например, с помощью [GLTFDocument](type-GLTFDocument.md) или [FBXDocument](type-FBXDocument.md).

<a id="entry-2d2b05aff4afa9"></a>

### `add_import_option(name: String, value: Variant) → void`

[resource_importer_scene.cpp, строка 82](../source/editor/8fa1a77ba17c87.html#f2)

Добавьте определенную опцию импорта (только имя и значение по умолчанию). Эту функцию можно вызвать только из `_get_import_options`.

<a id="entry-ec11d25f459ffe"></a>

### `add_import_option_advanced(type: int, name: String, default_value: Variant, hint: int = 0, hint_string: String = "", usage_flags: int = 6) → void`

[resource_importer_scene.cpp, строка 87](../source/editor/8fa1a77ba17c87.html#f3)

Аргумент `type` · Перечисление `Variant.Type`

Аргумент `hint` · Перечисление `PropertyHint`

Добавить конкретную опцию импорта. Эту функцию можно вызвать только из `_get_import_options`.

## Константы и перечисления

<a id="entry-79f8fca204608b"></a>

### `IMPORT_SCENE`

Значение `1` · Перечисление `ImportFlags` · Битовая маска `true`

Неиспользуемый флаг (при включении не оказывает никакого эффекта).

<a id="entry-543bc11de6e0b5"></a>

### `IMPORT_ANIMATION`

Значение `2` · Перечисление `ImportFlags` · Битовая маска `true`

Импортируйте анимации из 3D-сцены. При импорте сцены в качестве [AnimationLibrary](type-AnimationLibrary.md) этот флаг всегда включен.

<a id="entry-384e7defcaa4ca"></a>

### `IMPORT_FAIL_ON_MISSING_DEPENDENCIES`

Значение `4` · Перечисление `ImportFlags` · Битовая маска `true`

Неиспользуемый флаг (при включении не оказывает никакого эффекта).

<a id="entry-fba4d392084b1e"></a>

### `IMPORT_GENERATE_TANGENT_ARRAYS`

Значение `8` · Перечисление `ImportFlags` · Битовая маска `true`

Если `true`, сгенерируйте касательные вершины с помощью [Mikktspace](http://www.mikktspace.com/), если входные сетки не содержат данных о касательных. По возможности рекомендуется позволить программному обеспечению для 3D-моделирования генерировать касательные при экспорте, а не полагаться на эту опцию. Касательные необходимы для корректного отображения карт нормалей и высот, а также любых функций материала/шейдера, требующих касательных.
Если вам не нужны функции материала, требующие касательных, отключение этой опции может уменьшить размер выходного файла и ускорить импорт, если исходный 3D-файл не содержит касательных.

<a id="entry-d881c1b43e28ea"></a>

### `IMPORT_USE_NAMED_SKIN_BINDS`

Значение `16` · Перечисление `ImportFlags` · Битовая маска `true`

Если этот параметр отмечен, используйте именованные [Skin](type-Skin.md) для анимации. Узел [MeshInstance3D](type-MeshInstance3D.md) содержит 3 важных свойства: скелет [NodePath](type-NodePath.md), указывающий на узел [Skeleton3D](type-Skeleton3D.md) (обычно `..`), сетку и скин:
- Узел [Skeleton3D](type-Skeleton3D.md) содержит список костей с именами, их позами и состояниями покоя, имя и родительскую кость.
- Сетка содержит все необходимые данные о вершинах для отображения сетки. С точки зрения сетки, она знает, как происходит распределение весов вершин, и использует некоторую внутреннюю нумерацию, часто импортируемую из программного обеспечения для 3D-моделирования.
- Скин содержит информацию, необходимую для привязки этой сетки к этому Skeleton3D. Для каждого из внутренних идентификаторов костей, выбранных программным обеспечением для 3D-моделирования, он содержит две вещи. Во-первых, матрицу, известную как матрица привязки позы, обратная матрица привязки или сокращенно IBM. Во-вторых, [Skin](type-Skin.md) содержит имя каждой кости (если этот флаг включен) или индекс кости в списке [Skeleton3D](type-Skeleton3D.md) (если этот флаг отключен).
Вместе эта информация достаточна, чтобы сообщить Godot, как использовать позы костей в узле [Skeleton3D](type-Skeleton3D.md) и для рендеринга сетки каждого [MeshInstance3D](type-MeshInstance3D.md). Обратите внимание, что каждый [MeshInstance3D](type-MeshInstance3D.md) может использовать общие привязки, как это часто бывает в моделях, экспортированных из Blender, или каждый [MeshInstance3D](type-MeshInstance3D.md) может использовать отдельный объект [Skin](type-Skin.md), как это часто бывает в моделях, экспортированных из других инструментов, таких как Maya.

<a id="entry-bba47d94b4ef8c"></a>

### `IMPORT_DISCARD_MESHES_AND_MATERIALS`

Значение `32` · Перечисление `ImportFlags` · Битовая маска `true`

Игнорировать сетки и материалы при импорте. При импорте сцены в формате [AnimationLibrary](type-AnimationLibrary.md) этот флаг всегда включен.

<a id="entry-7a10b6c1e8b448"></a>

### `IMPORT_FORCE_DISABLE_MESH_COMPRESSION`

Значение `64` · Перечисление `ImportFlags` · Битовая маска `true`

Если `true`, сжатие сетки не будет использоваться. Рассмотрите возможность включения, если вы заметили блочные артефакты в нормалях сетки или UV, или если у вас есть сетки, которые больше нескольких тысяч метров в каждом направлении.

## Реализация в исходниках

- [editor/import/3d/resource_importer_scene.cpp](../source/editor/8fa1a77ba17c87.html)
- [editor/import/3d/resource_importer_scene.h](../source/editor/92245e089b670f.html)
