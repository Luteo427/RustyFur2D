# Texture2DRD

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Texture2DRD.xml)

Текстура для 2D, привязанная к текстуре, созданной на [RenderingDevice](type-RenderingDevice.md).

Этот класс текстур позволяет использовать 2D-текстуру, созданную непосредственно на [RenderingDevice](type-RenderingDevice.md), в качестве текстуры для материалов, мешей и т. д.
**Примечание:** [Texture2DRD](type-Texture2DRD.md) предназначен для низкоуровневого использования с [RenderingDevice](type-RenderingDevice.md). В большинстве случаев используйте [Texture2D](type-Texture2D.md) вместо него.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Compute Texture demo](https://godotengine.org/asset-library/asset/2764)

## Свойства

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для Texture2DRD.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-0fda3bb57d968a"></a>

### `texture_rd_rid`

Тип `RID` · Запись `set_texture_rd_rid` · Чтение `get_texture_rd_rid`

RID объекта текстуры, созданного на [RenderingDevice](type-RenderingDevice.md).

## Дополнительные методы в дампе Windows

<a id="entry-040411ec3dfc27"></a>

### `set_texture_rd_rid(texture_rd_rid: RID) → void`

[texture_rd.cpp, строка 78](../source/scene/53491077374983.html#f6)

Записывает значение свойства `texture_rd_rid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c47b207d20a328"></a>

### `get_texture_rd_rid() → RID`

[texture_rd.cpp, строка 117](../source/scene/53491077374983.html#f8)

Возвращает значение свойства `texture_rd_rid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/texture_rd.cpp](../source/scene/53491077374983.html)
