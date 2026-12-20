# GLTFDocument

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFDocument.xml)

Класс для импорта и экспорта файлов glTF в Godot и из него.

GLTFDocument поддерживает чтение данных из файла glTF, буфера или сцены Godot. Затем эти данные можно записать в файловую систему, буфер или использовать для создания сцены Godot.
Все данные в сцене glTF хранятся в классе [GLTFState](type-GLTFState.md). GLTFDocument обрабатывает объекты состояния, но не содержит никаких данных самой сцены. GLTFDocument имеет переменные-члены для хранения параметров конфигурации экспорта, таких как формат изображения, но в остальном не имеет состояния. Несколько сцен можно обрабатывать с теми же настройками, используя тот же объект GLTFDocument и разные объекты [GLTFState](type-GLTFState.md).
GLTFDocument можно расширить с помощью произвольной функциональности, расширив класс [GLTFDocumentExtension](type-GLTFDocumentExtension.md) и зарегистрировав его в GLTFDocument через `register_gltf_document_extension`. Это позволяет импортировать и экспортировать пользовательские данные.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [glTF 'What the duck?' guide](https://www.khronos.org/files/gltf20-reference-guide.pdf)
- [Khronos glTF specification](https://registry.khronos.org/glTF/)

## Методы

<a id="entry-bba4cca391ecef"></a>

### `append_from_buffer(bytes: PackedByteArray, base_path: String, state: GLTFState, flags: int = 0) → int`

[gltf_document.cpp, строка 7313](../source/modules/fdf33f6fcd2b12.html#f154)

Перечисление результата `Error`

Принимает [PackedByteArray](type-PackedByteArray.md), определяющий glTF, и импортирует данные в заданный объект [GLTFState](type-GLTFState.md) через параметр `state`.
**Примечание:** `base_path` сообщает `append_from_buffer`, где найти зависимости, и может быть пустым.

<a id="entry-46cfaaf28177c9"></a>

### `append_from_file(path: String, state: GLTFState, flags: int = 0, base_path: String = "") → int`

[gltf_document.cpp, строка 7336](../source/modules/fdf33f6fcd2b12.html#f155)

Перечисление результата `Error`

Берет путь к файлу glTF и импортирует данные по этому пути к файлу в указанный объект [GLTFState](type-GLTFState.md) через параметр `state`.
**Примечание:** Параметр `base_path` сообщает `append_from_file`, где искать зависимости, и может быть пустым.

<a id="entry-739b5171bbc8d8"></a>

### `append_from_scene(node: Node, state: GLTFState, flags: int = 0) → int`

[gltf_document.cpp, строка 7267](../source/modules/fdf33f6fcd2b12.html#f153)

Перечисление результата `Error`

Берет узел сцены Godot Engine и экспортирует его и его потомков в заданный объект [GLTFState](type-GLTFState.md) через параметр `state`.

<a id="entry-66238b73a15f6b"></a>

### `export_object_model_property(state: GLTFState, node_path: NodePath, godot_node: Node, gltf_node_index: int) → GLTFObjectModelProperty`

[gltf_document.cpp, строка 5349](../source/modules/fdf33f6fcd2b12.html#f121)

Модификаторы `static`

Определяет сопоставление между заданным Godot `node_path` и соответствующим указателем(ями) JSON объектной модели glTF в сгенерированном файле glTF. Подробности этого сопоставления возвращаются в объекте [GLTFObjectModelProperty](type-GLTFObjectModelProperty.md). Дополнительные сопоставления могут быть предоставлены с помощью метода обратного вызова `GLTFDocumentExtension._import_object_model_property`.

<a id="entry-76ee105d28975f"></a>

### `generate_buffer(state: GLTFState) → PackedByteArray`

[gltf_document.cpp, строка 7191](../source/modules/fdf33f6fcd2b12.html#f150)

Принимает объект [GLTFState](type-GLTFState.md) через параметр `state` и возвращает glTF [PackedByteArray](type-PackedByteArray.md).

<a id="entry-ebd564483fceb9"></a>

### `generate_scene(state: GLTFState, bake_fps: float = 30, trimming: bool = false, remove_immutable_tracks: bool = true) → Node`

[gltf_document.cpp, строка 7217](../source/modules/fdf33f6fcd2b12.html#f152)

Принимает объект [GLTFState](type-GLTFState.md) через параметр `state` и возвращает узел сцены Godot Engine.
Параметр `bake_fps` переопределяет bake_fps в `state`.

<a id="entry-66fea161c787d5"></a>

### `get_supported_gltf_extensions() → PackedStringArray`

[gltf_document.cpp, строка 6958](../source/modules/fdf33f6fcd2b12.html#f144)

Модификаторы `static`

Возвращает список всех поддерживаемых расширений glTF, включая расширения, поддерживаемые непосредственно движком, и расширения, поддерживаемые пользовательскими плагинами, регистрирующими классы [GLTFDocumentExtension](type-GLTFDocumentExtension.md).
**Примечание:** Если этот метод запущен до регистрации GLTFDocumentExtension, его расширения не будут включены в список. Обязательно запускайте этот метод только после регистрации всех расширений. Если вы запускаете его при запуске движка, рассмотрите возможность ожидания кадра перед вызовом этого метода, чтобы убедиться, что все расширения зарегистрированы.

<a id="entry-bdd9c50a48d228"></a>

### `import_object_model_property(state: GLTFState, json_pointer: String) → GLTFObjectModelProperty`

[gltf_document.cpp, строка 5095](../source/modules/fdf33f6fcd2b12.html#f119)

Модификаторы `static`

Определяет сопоставление между заданной моделью объекта glTF `json_pointer` и соответствующим путям узла Godot в сгенерированной сцене Godot. Подробности этого сопоставления возвращаются в объекте [GLTFObjectModelProperty](type-GLTFObjectModelProperty.md). Дополнительные сопоставления могут быть предоставлены с помощью метода обратного вызова `GLTFDocumentExtension._export_object_model_property`.

<a id="entry-e1ad4798695653"></a>

### `register_gltf_document_extension(extension: GLTFDocumentExtension, first_priority: bool = false) → void`

[gltf_document.cpp, строка 6936](../source/modules/fdf33f6fcd2b12.html#f140)

Модификаторы `static`

Регистрирует заданный экземпляр [GLTFDocumentExtension](type-GLTFDocumentExtension.md) с GLTFDocument. Если `first_priority` равен `true`, это расширение будет запущено первым. В противном случае оно будет запущено последним.
**Примечание:** Как и сам GLTFDocument, все классы GLTFDocumentExtension должны быть без состояния для правильной работы. Если вам нужно сохранить данные, используйте методы `set_additional_data` и `get_additional_data` в [GLTFState](type-GLTFState.md) или [GLTFNode](type-GLTFNode.md).

<a id="entry-586d1f92a892be"></a>

### `unregister_gltf_document_extension(extension: GLTFDocumentExtension) → void`

[gltf_document.cpp, строка 6946](../source/modules/fdf33f6fcd2b12.html#f141)

Модификаторы `static`

Отменяет регистрацию указанного экземпляра [GLTFDocumentExtension](type-GLTFDocumentExtension.md).

<a id="entry-09b873c1ee53b1"></a>

### `write_to_filesystem(state: GLTFState, path: String) → int`

[gltf_document.cpp, строка 7202](../source/modules/fdf33f6fcd2b12.html#f151)

Перечисление результата `Error`

Принимает объект [GLTFState](type-GLTFState.md) через параметр `state` и записывает файл glTF в файловую систему.
**Примечание:** Расширение файла glTF определяет, является ли он двоичным файлом .glb или текстовым файлом .gltf.

## Свойства

<a id="entry-2a1ce029a1113d"></a>

### `fallback_image_format`

Тип `String` · Запись `set_fallback_image_format` · Чтение `get_fallback_image_format` · По умолчанию `"None"`

Удобное для пользователя, имя резервного формата изображения. Используется при экспорте файла glTF, включая запись в файл и запись в массив байтов.
Это свойство может быть только одним из "None", "PNG" или "JPEG" и используется только тогда, когда `image_format` не является одним из "None", "PNG" или "JPEG". Если требуется иметь несколько форматов изображений с расширением, это можно сделать с помощью класса [GLTFDocumentExtension](type-GLTFDocumentExtension.md) — это свойство охватывает только вариант использования предоставления базового резервного изображения glTF при использовании пользовательского формата изображения.

<a id="entry-7e2312aabaa35b"></a>

### `fallback_image_quality`

Тип `float` · Запись `set_fallback_image_quality` · Чтение `get_fallback_image_quality` · По умолчанию `0.25`

Качество резервного изображения, если таковое имеется. Для файлов PNG это уменьшает изображение по обоим измерениям на этот коэффициент. Для файлов JPEG это качество изображения с потерями. Рекомендуется низкое значение, поскольку включение нескольких высококачественных изображений в файл glTF сводит на нет выигрыш в размере файла за счет использования более эффективного формата изображения.

<a id="entry-c8ae165a0c1cc8"></a>

### `image_format`

Тип `String` · Запись `set_image_format` · Чтение `get_image_format` · По умолчанию `"PNG"`

Удобное для пользователя название формата экспортируемого изображения. Используется при экспорте файла glTF, включая запись в файл и запись в массив байтов.
По умолчанию Godot допускает следующие параметры: «None», «PNG», «JPEG», «Lossless WebP» и «Lossy WebP». Поддержка дополнительных форматов изображений может быть добавлена в классы [GLTFDocumentExtension](type-GLTFDocumentExtension.md). Один класс расширения может предоставлять несколько параметров для конкретного используемого формата или даже параметр, который использует несколько форматов одновременно.

<a id="entry-88e6778e724ee2"></a>

### `lossy_quality`

Тип `float` · Запись `set_lossy_quality` · Чтение `get_lossy_quality` · По умолчанию `0.75`

Если `image_format` — это формат изображения с потерями (lossy), это определяет качество изображения с потерями. В диапазоне от `0.0` до `1.0`, где `0.0` — самое низкое качество, а `1.0` — самое высокое качество. Качество с потерями `1.0` не то же самое, что и без потерь.

<a id="entry-d8c9e81040ce4f"></a>

### `root_node_mode`

Тип `int` · Запись `set_root_node_mode` · Чтение `get_root_node_mode` · Перечисление `GLTFDocument.RootNodeMode` · По умолчанию `0`

Как обрабатывать корневой узел во время экспорта. Значение по умолчанию и рекомендуемое значение — `ROOT_NODE_MODE_SINGLE_ROOT`.
**Примечание:** Независимо от того, как экспортируется файл glTF, при импорте тип и имя корневого узла можно переопределить на вкладке настроек импорта сцены.

<a id="entry-7d612022ff5495"></a>

### `texture_map_mode`

Тип `int` · Запись `set_texture_map_mode` · Чтение `get_texture_map_mode` · Перечисление `GLTFDocument.TextureMapMode` · По умолчанию `1`

Как обрабатывать текстурные карты во время импорта. Значение по умолчанию и рекомендуемое значение — `TEXTURE_MAP_MODE_REMAP_TO_STANDARD_MATERIAL`, которое автоматически переназначает карты текстур из гибкой системы текстурных карт glTF на более специфические слоты текстурных карт в классе [StandardMaterial3D](type-StandardMaterial3D.md) Godot. В качестве альтернативы можно использовать `TEXTURE_MAP_MODE_DO_NOT_REMAP` для сохранения исходных текстурных карт из файла glTF, что может быть желательно при использовании файла glTF с пользовательскими шейдерами, но может отображаться некорректно со встроенными материалами Godot.

<a id="entry-7e656eb7a05e0e"></a>

### `visibility_mode`

Тип `int` · Запись `set_visibility_mode` · Чтение `get_visibility_mode` · Перечисление `GLTFDocument.VisibilityMode` · По умолчанию `0`

Как работать с видимостью узлов во время экспорта. Эта настройка ничего не делает, если все узлы видны. Значение по умолчанию и рекомендуемое значение — `VISIBILITY_MODE_INCLUDE_REQUIRED`, которое использует расширение `KHR_node_visibility`.

## Константы и перечисления

<a id="entry-ddd8735148a721"></a>

### `ROOT_NODE_MODE_SINGLE_ROOT`

Значение `0` · Перечисление `RootNodeMode`

Обрабатывать корневой узел сцены Godot как корневой узел файла glTF и отмечать его как единственный корневой узел с помощью расширения glTF `GODOT_single_root`. Это будет проанализировано так же, как `ROOT_NODE_MODE_KEEP_ROOT`, если реализация не поддерживает `GODOT_single_root`.

<a id="entry-47da253d479d94"></a>

### `ROOT_NODE_MODE_KEEP_ROOT`

Значение `1` · Перечисление `RootNodeMode`

Обрабатывайте корневой узел сцены Godot как корневой узел файла glTF, но не помечайте его как что-то особенное. При импорте в Godot будет сгенерирован дополнительный корневой узел. Это использует только функции vanilla glTF. Это эквивалентно поведению в Godot 4.1 и более ранних версиях.

<a id="entry-24bb43d94bf5ce"></a>

### `ROOT_NODE_MODE_MULTI_ROOT`

Значение `2` · Перечисление `RootNodeMode`

Обрабатывать корневой узел сцены Godot как имя сцены glTF и добавлять все его дочерние элементы как корневые узлы файла glTF. Это использует только ванильные функции glTF. Это позволяет избежать дополнительного корневого узла, но будет сохранено только имя корневого узла сцены Godot, поскольку оно не будет сохранено как узел.

<a id="entry-77055fea797d6d"></a>

### `TEXTURE_MAP_MODE_DO_NOT_REMAP`

Значение `0` · Перечисление `TextureMapMode`

Импортируйте текстурные карты из файла glTF как есть, не пытаясь подогнать их под конкретные слоты текстур, подходящие для встроенных материалов Godot. Это может быть желательно при использовании файла glTF с пользовательскими шейдерами, но может отображаться некорректно со встроенными материалами Godot. Это эквивалентно поведению в Godot 4.6 и более ранних версиях.

<a id="entry-b4c6f0c69f3bfd"></a>

### `TEXTURE_MAP_MODE_REMAP_TO_STANDARD_MATERIAL`

Значение `1` · Перечисление `TextureMapMode`

Импортируйте текстурные карты из файла glTF, переназначив их на наиболее подходящие слоты текстур в соответствии с классом [StandardMaterial3D](type-StandardMaterial3D.md) Godot. Это поведение по умолчанию.

<a id="entry-27db0f7f683591"></a>

### `VISIBILITY_MODE_INCLUDE_REQUIRED`

Значение `0` · Перечисление `VisibilityMode`

Если сцена содержит какие-либо невидимые узлы, включите их, отметьте их как невидимые с помощью `KHR_node_visibility` и потребуйте, чтобы импортеры учитывали их невидимость. Недостаток: если импортер не поддерживает `KHR_node_visibility`, файл не может быть импортирован.

<a id="entry-c9ec358b1ec6d7"></a>

### `VISIBILITY_MODE_INCLUDE_OPTIONAL`

Значение `1` · Перечисление `VisibilityMode`

Если сцена содержит какие-либо невидимые узлы, включите их, отметьте их как невидимые с помощью `KHR_node_visibility` и не предъявляйте никаких требований к импортерам. Недостаток: если импортер не поддерживает `KHR_node_visibility`, невидимые объекты будут видны.

<a id="entry-c543eed6dfbb7c"></a>

### `VISIBILITY_MODE_EXCLUDE`

Значение `2` · Перечисление `VisibilityMode`

Если сцена содержит какие-либо невидимые узлы, не включайте их в экспорт. Это то же самое, что и в Godot 4.4 и более ранних версиях. Недостаток: невидимые узлы не будут существовать в экспортированном файле.

<a id="entry-9585f432f728c7"></a>

### `IMPORT_FLAG_GENERATE_TANGENT_ARRAYS`

Значение `8` · Перечисление `ImportFlags` · Битовая маска `true`

Если `true`, сгенерируйте касательные вершины с помощью [Mikktspace](http://www.mikktspace.com/), если входные сетки не содержат данных о касательных. По возможности рекомендуется позволить программному обеспечению для 3D-моделирования генерировать касательные при экспорте, а не полагаться на эту опцию. Касательные необходимы для корректного отображения карт нормалей и высот, а также любых функций материала/шейдера, требующих касательных.
Если вам не нужны функции материала, требующие касательных, отключение этой опции может уменьшить размер выходного файла и ускорить импорт, если исходный 3D-файл не содержит касательных.

<a id="entry-e5164aac854356"></a>

### `IMPORT_FLAG_USE_NAMED_SKIN_BINDS`

Значение `16` · Перечисление `ImportFlags` · Битовая маска `true`

Если этот параметр отмечен, используйте именованные [Skin](type-Skin.md) для анимации. Узел [MeshInstance3D](type-MeshInstance3D.md) содержит 3 важных свойства: скелет [NodePath](type-NodePath.md), указывающий на узел [Skeleton3D](type-Skeleton3D.md) (обычно `..`), сетку и скин:
- Узел [Skeleton3D](type-Skeleton3D.md) содержит список костей с именами, их позами и состояниями покоя, имя и родительскую кость.
- Сетка содержит все необходимые данные о вершинах для отображения сетки. С точки зрения сетки, она знает, как происходит распределение весов вершин, и использует некоторую внутреннюю нумерацию, часто импортируемую из программного обеспечения для 3D-моделирования.
- Скин содержит информацию, необходимую для привязки этой сетки к этому Skeleton3D. Для каждого из внутренних идентификаторов костей, выбранных программным обеспечением для 3D-моделирования, он содержит две вещи. Во-первых, матрицу, известную как матрица привязки позы, обратная матрица привязки или сокращенно IBM. Во-вторых, [Skin](type-Skin.md) содержит имя каждой кости (если этот флаг включен) или индекс кости в списке [Skeleton3D](type-Skeleton3D.md) (если этот флаг отключен).
Вместе эта информация достаточна, чтобы сообщить Godot, как использовать позы костей в узле [Skeleton3D](type-Skeleton3D.md) и для рендеринга сетки каждого [MeshInstance3D](type-MeshInstance3D.md). Обратите внимание, что каждый [MeshInstance3D](type-MeshInstance3D.md) может использовать общие привязки, как это часто бывает в моделях, экспортированных из Blender, или каждый [MeshInstance3D](type-MeshInstance3D.md) может использовать отдельный объект [Skin](type-Skin.md), как это часто бывает в моделях, экспортированных из других инструментов, таких как Maya.

<a id="entry-48495dc9072313"></a>

### `IMPORT_FLAG_DISCARD_MESHES_AND_MATERIALS`

Значение `32` · Перечисление `ImportFlags` · Битовая маска `true`

Игнорировать сетки и материалы при импорте. При импорте сцены в формате [AnimationLibrary](type-AnimationLibrary.md) этот флаг всегда включен.

<a id="entry-b1565dbfa53633"></a>

### `IMPORT_FLAG_FORCE_DISABLE_MESH_COMPRESSION`

Значение `64` · Перечисление `ImportFlags` · Битовая маска `true`

Если `true`, сжатие сетки не будет использоваться. Рассмотрите возможность включения, если вы заметили блочные артефакты в нормалях сетки или UV, или если у вас есть сетки, которые больше нескольких тысяч метров в каждом направлении.

## Дополнительные методы в дампе Windows

<a id="entry-150266aa73c821"></a>

### `set_image_format(image_format: String) → void`

[gltf_document.cpp, строка 1991](../source/modules/fdf33f6fcd2b12.html#f43)

Записывает значение свойства `image_format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c9c936ad701286"></a>

### `get_image_format() → String`

[gltf_document.cpp, строка 1995](../source/modules/fdf33f6fcd2b12.html#f44)

Возвращает значение свойства `image_format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-031d067caa8d28"></a>

### `set_lossy_quality(lossy_quality: float) → void`

[gltf_document.cpp, строка 1999](../source/modules/fdf33f6fcd2b12.html#f45)

Записывает значение свойства `lossy_quality`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f61a4cc91a05e4"></a>

### `get_lossy_quality() → float`

[gltf_document.cpp, строка 2003](../source/modules/fdf33f6fcd2b12.html#f46)

Возвращает значение свойства `lossy_quality`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d3f5e0b1a4251d"></a>

### `set_fallback_image_format(fallback_image_format: String) → void`

[gltf_document.cpp, строка 2007](../source/modules/fdf33f6fcd2b12.html#f47)

Записывает значение свойства `fallback_image_format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94a143374bd34d"></a>

### `get_fallback_image_format() → String`

[gltf_document.cpp, строка 2011](../source/modules/fdf33f6fcd2b12.html#f48)

Возвращает значение свойства `fallback_image_format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b4f6773eb9e351"></a>

### `set_fallback_image_quality(fallback_image_quality: float) → void`

[gltf_document.cpp, строка 2015](../source/modules/fdf33f6fcd2b12.html#f49)

Записывает значение свойства `fallback_image_quality`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-19393c9b9ec075"></a>

### `get_fallback_image_quality() → float`

[gltf_document.cpp, строка 2019](../source/modules/fdf33f6fcd2b12.html#f50)

Возвращает значение свойства `fallback_image_quality`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4e5fb053d98a60"></a>

### `set_root_node_mode(root_node_mode: enum::GLTFDocument.RootNodeMode) → void`

[gltf_document.cpp, строка 7385](../source/modules/fdf33f6fcd2b12.html#f157)

Записывает значение свойства `root_node_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9c9a4ae624e897"></a>

### `get_root_node_mode() → enum::GLTFDocument.RootNodeMode`

[gltf_document.cpp, строка 7389](../source/modules/fdf33f6fcd2b12.html#f158)

Возвращает значение свойства `root_node_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6b5e51ec2f91ce"></a>

### `set_texture_map_mode(texture_map_mode: enum::GLTFDocument.TextureMapMode) → void`

[gltf_document.cpp, строка 7393](../source/modules/fdf33f6fcd2b12.html#f159)

Записывает значение свойства `texture_map_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9ccd9b460c9a26"></a>

### `get_texture_map_mode() → enum::GLTFDocument.TextureMapMode`

[gltf_document.h, строка 117](../source/modules/37cb4c2a92ea99.html#f0)

Возвращает значение свойства `texture_map_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-843f90c1da328b"></a>

### `set_visibility_mode(visibility_mode: enum::GLTFDocument.VisibilityMode) → void`

[gltf_document.cpp, строка 7397](../source/modules/fdf33f6fcd2b12.html#f160)

Записывает значение свойства `visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8615ca99238855"></a>

### `get_visibility_mode() → enum::GLTFDocument.VisibilityMode`

[gltf_document.cpp, строка 7401](../source/modules/fdf33f6fcd2b12.html#f161)

Возвращает значение свойства `visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/gltf/gltf_document.cpp](../source/modules/fdf33f6fcd2b12.html)
- [modules/gltf/gltf_document.h](../source/modules/37cb4c2a92ea99.html)
