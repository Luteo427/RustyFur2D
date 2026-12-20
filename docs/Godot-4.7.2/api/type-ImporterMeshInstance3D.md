# ImporterMeshInstance3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImporterMeshInstance3D.xml)

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-97b0a13bdc15ca"></a>

### `cast_shadow`

Тип `int` · Запись `set_cast_shadows_setting` · Чтение `get_cast_shadows_setting` · Перечисление `GeometryInstance3D.ShadowCastingSetting` · По умолчанию `1`

Режим отбрасывания теней для импортируемого экземпляра геометрии.

<a id="entry-52596d9acf9805"></a>

### `layer_mask`

Тип `int` · Запись `set_layer_mask` · Чтение `get_layer_mask` · По умолчанию `1`

Битовая маска слоёв видимости импортируемого экземпляра.

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `ImporterMesh` · Запись `set_mesh` · Чтение `get_mesh`

ImporterMesh с геометрией, из которой при импорте формируется меш сцены.

<a id="entry-4d96dd485e58f5"></a>

### `skeleton_path`

Тип `NodePath` · Запись `set_skeleton_path` · Чтение `get_skeleton_path` · По умолчанию `NodePath("")`

Путь к узлу скелета, с которым связывается экземпляр меша.

<a id="entry-93bf1c8652e587"></a>

### `skin`

Тип `Skin` · Запись `set_skin` · Чтение `get_skin`

Ресурс привязки меша к костям скелета.

<a id="entry-3a7cec1eacc770"></a>

### `visibility_range_begin`

Тип `float` · Запись `set_visibility_range_begin` · Чтение `get_visibility_range_begin` · По умолчанию `0.0`

Начальная дистанция диапазона видимости экземпляра.

<a id="entry-067c1f2fc78b00"></a>

### `visibility_range_begin_margin`

Тип `float` · Запись `set_visibility_range_begin_margin` · Чтение `get_visibility_range_begin_margin` · По умолчанию `0.0`

Ширина переходной области у ближней границы диапазона видимости.

<a id="entry-afe66f943c54e3"></a>

### `visibility_range_end`

Тип `float` · Запись `set_visibility_range_end` · Чтение `get_visibility_range_end` · По умолчанию `0.0`

Конечная дистанция диапазона видимости экземпляра.

<a id="entry-508526b31dca81"></a>

### `visibility_range_end_margin`

Тип `float` · Запись `set_visibility_range_end_margin` · Чтение `get_visibility_range_end_margin` · По умолчанию `0.0`

Ширина переходной области у дальней границы диапазона видимости.

<a id="entry-eb2eb26e6629cd"></a>

### `visibility_range_fade_mode`

Тип `int` · Запись `set_visibility_range_fade_mode` · Чтение `get_visibility_range_fade_mode` · Перечисление `GeometryInstance3D.VisibilityRangeFadeMode` · По умолчанию `0`

Режим перехода между уровнями видимости около границ диапазона.

## Дополнительные методы в дампе Windows

<a id="entry-6e05a7d4fcda89"></a>

### `set_mesh(mesh: ImporterMesh) → void`

[importer_mesh_instance_3d.cpp, строка 36](../source/scene/74b9b2c6747993.html#f0)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00cd3f95900a9d"></a>

### `get_mesh() → ImporterMesh`

[importer_mesh_instance_3d.cpp, строка 39](../source/scene/74b9b2c6747993.html#f1)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2eb08e8b16736"></a>

### `set_skin(skin: Skin) → void`

[importer_mesh_instance_3d.cpp, строка 43](../source/scene/74b9b2c6747993.html#f2)

Записывает значение свойства `skin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be2de238f571b"></a>

### `get_skin() → Skin`

[importer_mesh_instance_3d.cpp, строка 46](../source/scene/74b9b2c6747993.html#f3)

Возвращает значение свойства `skin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dc8dc2d822af5c"></a>

### `set_skeleton_path(skeleton_path: NodePath) → void`

[importer_mesh_instance_3d.cpp, строка 66](../source/scene/74b9b2c6747993.html#f6)

Записывает значение свойства `skeleton_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c077e040495ef0"></a>

### `get_skeleton_path() → NodePath`

[importer_mesh_instance_3d.cpp, строка 69](../source/scene/74b9b2c6747993.html#f7)

Возвращает значение свойства `skeleton_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fdab3a37ba0e2e"></a>

### `set_layer_mask(layer_mask: int) → void`

[importer_mesh_instance_3d.cpp, строка 77](../source/scene/74b9b2c6747993.html#f9)

Записывает значение свойства `layer_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878924675148ff"></a>

### `get_layer_mask() → int`

[importer_mesh_instance_3d.cpp, строка 73](../source/scene/74b9b2c6747993.html#f8)

Возвращает значение свойства `layer_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0f841dccd459c5"></a>

### `set_cast_shadows_setting(shadow_casting_setting: enum::GeometryInstance3D.ShadowCastingSetting) → void`

[importer_mesh_instance_3d.cpp, строка 81](../source/scene/74b9b2c6747993.html#f10)

Записывает значение свойства `cast_shadow`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4db846153b826a"></a>

### `get_cast_shadows_setting() → enum::GeometryInstance3D.ShadowCastingSetting`

[importer_mesh_instance_3d.cpp, строка 85](../source/scene/74b9b2c6747993.html#f11)

Возвращает значение свойства `cast_shadow`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c811d815db0c0"></a>

### `set_visibility_range_end_margin(distance: float) → void`

[importer_mesh_instance_3d.cpp, строка 116](../source/scene/74b9b2c6747993.html#f18)

Записывает значение свойства `visibility_range_end_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dbbb963a802ceb"></a>

### `get_visibility_range_end_margin() → float`

[importer_mesh_instance_3d.cpp, строка 121](../source/scene/74b9b2c6747993.html#f19)

Возвращает значение свойства `visibility_range_end_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80f4b4dec95d55"></a>

### `set_visibility_range_end(distance: float) → void`

[importer_mesh_instance_3d.cpp, строка 98](../source/scene/74b9b2c6747993.html#f14)

Записывает значение свойства `visibility_range_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8bb2e14ef63841"></a>

### `get_visibility_range_end() → float`

[importer_mesh_instance_3d.cpp, строка 103](../source/scene/74b9b2c6747993.html#f15)

Возвращает значение свойства `visibility_range_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0e4a220e1168bf"></a>

### `set_visibility_range_begin_margin(distance: float) → void`

[importer_mesh_instance_3d.cpp, строка 107](../source/scene/74b9b2c6747993.html#f16)

Записывает значение свойства `visibility_range_begin_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc37c0c25273ef"></a>

### `get_visibility_range_begin_margin() → float`

[importer_mesh_instance_3d.cpp, строка 112](../source/scene/74b9b2c6747993.html#f17)

Возвращает значение свойства `visibility_range_begin_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35348630009fbe"></a>

### `set_visibility_range_begin(distance: float) → void`

[importer_mesh_instance_3d.cpp, строка 89](../source/scene/74b9b2c6747993.html#f12)

Записывает значение свойства `visibility_range_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d21318e0234d57"></a>

### `get_visibility_range_begin() → float`

[importer_mesh_instance_3d.cpp, строка 94](../source/scene/74b9b2c6747993.html#f13)

Возвращает значение свойства `visibility_range_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-691fc9efb09a45"></a>

### `set_visibility_range_fade_mode(mode: enum::GeometryInstance3D.VisibilityRangeFadeMode) → void`

[importer_mesh_instance_3d.cpp, строка 125](../source/scene/74b9b2c6747993.html#f20)

Записывает значение свойства `visibility_range_fade_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3bcb363a74c257"></a>

### `get_visibility_range_fade_mode() → enum::GeometryInstance3D.VisibilityRangeFadeMode`

[importer_mesh_instance_3d.cpp, строка 130](../source/scene/74b9b2c6747993.html#f21)

Возвращает значение свойства `visibility_range_fade_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/importer_mesh_instance_3d.cpp](../source/scene/74b9b2c6747993.html)
