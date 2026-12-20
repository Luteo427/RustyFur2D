# VisualShaderNodeParticleMeshEmitter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNodeParticleEmitter](type-VisualShaderNodeParticleEmitter.md) → [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParticleMeshEmitter.xml)

Узел визуального шейдера, который создает частицы, испускаемые в форме, определяемой [Mesh](type-Mesh.md).

[VisualShaderNodeParticleEmitter](type-VisualShaderNodeParticleEmitter.md), который заставляет частицы испускаться в форме назначенной `mesh`. Он будет испускаться из поверхностей сетки, либо всех, либо только из указанной.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `Mesh` · Запись `set_mesh` · Чтение `get_mesh`

[Mesh](type-Mesh.md), определяющая форму излучения.

<a id="entry-e9ab326869338d"></a>

### `surface_index`

Тип `int` · Запись `set_surface_index` · Чтение `get_surface_index` · По умолчанию `0`

Индекс поверхности, испускающей частицы. `use_all_surfaces` должен быть `false`, чтобы это вступило в силу.

<a id="entry-3f1746e5bb4387"></a>

### `use_all_surfaces`

Тип `bool` · Запись `set_use_all_surfaces` · Чтение `is_use_all_surfaces` · По умолчанию `true`

Если `true`, частицы будут испускаться со всех поверхностей сетки.

## Дополнительные методы в дампе Windows

<a id="entry-49f615b6512693"></a>

### `set_mesh(mesh: Mesh) → void`

[visual_shader_particle_nodes.cpp, строка 637](../source/modules/7a20c6972d9c7a.html#f48)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0865df0416333"></a>

### `get_mesh() → Mesh`

[visual_shader_particle_nodes.cpp, строка 655](../source/modules/7a20c6972d9c7a.html#f49)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f415c45a7e9ada"></a>

### `set_use_all_surfaces(enabled: bool) → void`

[visual_shader_particle_nodes.cpp, строка 659](../source/modules/7a20c6972d9c7a.html#f50)

Записывает значение свойства `use_all_surfaces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-06852ddbaf9b47"></a>

### `is_use_all_surfaces() → bool`

[visual_shader_particle_nodes.cpp, строка 667](../source/modules/7a20c6972d9c7a.html#f51)

Возвращает значение свойства `use_all_surfaces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ea005c284d3d72"></a>

### `set_surface_index(surface_index: int) → void`

[visual_shader_particle_nodes.cpp, строка 671](../source/modules/7a20c6972d9c7a.html#f52)

Записывает значение свойства `surface_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad4b05323ea53c"></a>

### `get_surface_index() → int`

[visual_shader_particle_nodes.cpp, строка 688](../source/modules/7a20c6972d9c7a.html#f53)

Возвращает значение свойства `surface_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.cpp](../source/modules/7a20c6972d9c7a.html)
