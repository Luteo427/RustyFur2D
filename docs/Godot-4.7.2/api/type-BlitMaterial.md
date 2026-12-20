# BlitMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BlitMaterial.xml)

Материал, обрабатывающий операцию blit, вызывает DrawableTexture.

Ресурс материала, который может использоваться классом DrawableTextures при обработке вызовов blit для отрисовки.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7790a1e76886df"></a>

### `blend_mode`

Тип `int` · Запись `set_blend_mode` · Чтение `get_blend_mode` · Перечисление `BlitMaterial.BlendMode` · По умолчанию `0`

Способ смешивания новой текстуры, полученной методом блистерной печати, с исходной текстурой DrawableTexture.

## Константы и перечисления

<a id="entry-a214b6ec60154c"></a>

### `BLEND_MODE_MIX`

Значение `0` · Перечисление `BlendMode`

Режим смешивания. Предполагается, что цвета не зависят от значения альфа (непрозрачности).

<a id="entry-1ad924c24769e8"></a>

### `BLEND_MODE_ADD`

Значение `1` · Перечисление `BlendMode`

Аддитивный режим смешивания.

<a id="entry-3fba90c7bf608a"></a>

### `BLEND_MODE_SUB`

Значение `2` · Перечисление `BlendMode`

Режим вычитающего смешивания.

<a id="entry-44a889bc7509f5"></a>

### `BLEND_MODE_MUL`

Значение `3` · Перечисление `BlendMode`

Многократное смешивание.

<a id="entry-ae57f8039e999b"></a>

### `BLEND_MODE_DISABLED`

Значение `4` · Перечисление `BlendMode`

Без режима наложения, прямое копирование цвета.

## Дополнительные методы в дампе Windows

<a id="entry-f9eef484eb2c8c"></a>

### `set_blend_mode(blend_mode: enum::BlitMaterial.BlendMode) → void`

[blit_material.cpp, строка 82](../source/scene/43f9a729363b47.html#f1)

Записывает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1df51b79b946a"></a>

### `get_blend_mode() → enum::BlitMaterial.BlendMode`

[blit_material.cpp, строка 90](../source/scene/43f9a729363b47.html#f2)

Возвращает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/blit_material.cpp](../source/scene/43f9a729363b47.html)
