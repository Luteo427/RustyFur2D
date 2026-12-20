# TextureLayeredRD

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextureLayeredRD.xml)

Абстрактный базовый класс для многослойных текстурных типов RD.

Базовый класс для [Texture2DArrayRD](type-Texture2DArrayRD.md), [TextureCubemapRD](type-TextureCubemapRD.md) и [TextureCubemapArrayRD](type-TextureCubemapArrayRD.md). Не может использоваться напрямую, но содержит все функции, необходимые для доступа к производным типам ресурсов.
**Примечание:** [TextureLayeredRD](type-TextureLayeredRD.md) предназначен для низкоуровневого использования с [RenderingDevice](type-RenderingDevice.md). В большинстве случаев используйте [TextureLayered](type-TextureLayered.md) вместо него.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Compute Texture demo](https://godotengine.org/asset-library/asset/2764)

## Свойства

<a id="entry-0fda3bb57d968a"></a>

### `texture_rd_rid`

Тип `RID` · Запись `set_texture_rd_rid` · Чтение `get_texture_rd_rid`

RID объекта текстуры, созданного на [RenderingDevice](type-RenderingDevice.md).

## Дополнительные методы в дампе Windows

<a id="entry-040411ec3dfc27"></a>

### `set_texture_rd_rid(texture_rd_rid: RID) → void`

[texture_rd.cpp, строка 181](../source/scene/53491077374983.html#f20)

Записывает значение свойства `texture_rd_rid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c47b207d20a328"></a>

### `get_texture_rd_rid() → RID`

[texture_rd.cpp, строка 244](../source/scene/53491077374983.html#f22)

Возвращает значение свойства `texture_rd_rid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/texture_rd.cpp](../source/scene/53491077374983.html)
