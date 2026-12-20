# MeshTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MeshTexture.xml)

Простая текстура, которая использует сетку для отрисовки.

Простая текстура, которая использует сетку для рисования самой себя. Она ограничена, поскольку флаги не могут быть изменены, а рисование областей не поддерживается.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-2f71cb579761fe"></a>

### `base_texture`

Тип `Texture2D` · Запись `set_base_texture` · Чтение `get_base_texture`

Устанавливает базовую текстуру, которую сетка будет использовать для отрисовки.

<a id="entry-07b950d54090e0"></a>

### `image_size`

Тип `Vector2` · Запись `set_image_size` · Чтение `get_image_size` · По умолчанию `Vector2(0, 0)`

Устанавливает размер изображения, необходимый для справки.

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `Mesh` · Запись `set_mesh` · Чтение `get_mesh`

Устанавливает сетку, используемую для рисования. Это должна быть сетка с использованием 2D вершин.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для MeshTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Дополнительные методы в дампе Windows

<a id="entry-49f615b6512693"></a>

### `set_mesh(mesh: Mesh) → void`

[mesh_texture.cpp, строка 53](../source/scene/2f32963a20b1b9.html#f4)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0865df0416333"></a>

### `get_mesh() → Mesh`

[mesh_texture.cpp, строка 57](../source/scene/2f32963a20b1b9.html#f5)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-198f3cf5f44757"></a>

### `set_image_size(size: Vector2) → void`

[mesh_texture.cpp, строка 61](../source/scene/2f32963a20b1b9.html#f6)

Записывает значение свойства `image_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-51cb55c200c2de"></a>

### `get_image_size() → Vector2`

[mesh_texture.cpp, строка 65](../source/scene/2f32963a20b1b9.html#f7)

Возвращает значение свойства `image_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b094133456f90"></a>

### `set_base_texture(texture: Texture2D) → void`

[mesh_texture.cpp, строка 69](../source/scene/2f32963a20b1b9.html#f8)

Записывает значение свойства `base_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-88245ea4126a8f"></a>

### `get_base_texture() → Texture2D`

[mesh_texture.cpp, строка 73](../source/scene/2f32963a20b1b9.html#f9)

Возвращает значение свойства `base_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/mesh_texture.cpp](../source/scene/2f32963a20b1b9.html)
