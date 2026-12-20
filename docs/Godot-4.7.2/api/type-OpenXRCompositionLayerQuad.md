# OpenXRCompositionLayerQuad

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRCompositionLayer](type-OpenXRCompositionLayer.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRCompositionLayerQuad.xml)

Слой композиции OpenXR, отображаемый как четырехугольник.

Слой композиции OpenXR, позволяющий визуализировать [SubViewport](type-SubViewport.md) на четырехугольнике.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-8957a8b1ad1ece"></a>

### `quad_size`

Тип `Vector2` · Запись `set_quad_size` · Чтение `get_quad_size` · По умолчанию `Vector2(1, 1)`

Размеры квадроцикла (четырехугольника).

## Дополнительные методы в дампе Windows

<a id="entry-3e976ef172c8a3"></a>

### `set_quad_size(size: Vector2) → void`

[openxr_composition_layer_quad.cpp, строка 71](../source/modules/6103e09dbb8d4f.html#f4)

Записывает значение свойства `quad_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ee5c9ba1a33d2"></a>

### `get_quad_size() → Vector2`

[openxr_composition_layer_quad.cpp, строка 79](../source/modules/6103e09dbb8d4f.html#f5)

Возвращает значение свойства `quad_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/scene/openxr_composition_layer_quad.cpp](../source/modules/6103e09dbb8d4f.html)
- [modules/openxr/scene/openxr_composition_layer_quad.h](../source/modules/71074745d5878b.html)
