# CurveXYZTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CurveXYZTexture.xml)

Одномерная текстура, в которой каналы красного, зеленого и синего цветов соответствуют точкам на трех кривых.

1D-текстура, в которой каналы красного, зеленого и синего цветов соответствуют точкам на 3-х единичных ресурсах [Curve](type-Curve.md). По сравнению с использованием отдельных [CurveTexture](type-CurveTexture.md), это еще больше упрощает задачу сохранения кривых в виде файлов изображений.
Если вам нужно сохранить только одну кривую в одной текстуре, используйте вместо этого [CurveTexture](type-CurveTexture.md). См. также [GradientTexture1D](type-GradientTexture1D.md) и [GradientTexture2D](type-GradientTexture2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9dff1dee0c666c"></a>

### `curve_x`

Тип `Curve` · Запись `set_curve_x` · Чтение `get_curve_x`

[Curve](type-Curve.md), которая отображается на красном канале текстуры. Должна быть единицей [Curve](type-Curve.md).

<a id="entry-f226bd102c73bc"></a>

### `curve_y`

Тип `Curve` · Запись `set_curve_y` · Чтение `get_curve_y`

[Curve](type-Curve.md), которая отображается на зеленом канале текстуры. Должна быть единицей [Curve](type-Curve.md).

<a id="entry-69d58427957b3b"></a>

### `curve_z`

Тип `Curve` · Запись `set_curve_z` · Чтение `get_curve_z`

[Curve](type-Curve.md), которая отображается на синем канале текстуры. Должна быть единицей [Curve](type-Curve.md).

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для CurveXYZTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `int` · Запись `set_width` · Чтение `get_width` · По умолчанию `256`

Ширина текстуры (в пикселях). Более высокие значения позволяют лучше представлять высокочастотные данные (например, резкие изменения направления) за счет увеличения времени генерации и использования памяти.

## Дополнительные методы в дампе Windows

<a id="entry-6bc67f80791973"></a>

### `set_width(width: int) → void`

[curve_texture.cpp, строка 197](../source/scene/21f089e57d0cef.html#f12)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e3f31e7e2e91d"></a>

### `set_curve_x(curve: Curve) → void`

[curve_texture.cpp, строка 241](../source/scene/21f089e57d0cef.html#f15)

Записывает значение свойства `curve_x`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9af9ffdd2c939f"></a>

### `get_curve_x() → Curve`

[curve_texture.cpp, строка 346](../source/scene/21f089e57d0cef.html#f19)

Возвращает значение свойства `curve_x`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3f30694944e9b2"></a>

### `set_curve_y(curve: Curve) → void`

[curve_texture.cpp, строка 254](../source/scene/21f089e57d0cef.html#f16)

Записывает значение свойства `curve_y`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4d04b18550a861"></a>

### `get_curve_y() → Curve`

[curve_texture.cpp, строка 350](../source/scene/21f089e57d0cef.html#f20)

Возвращает значение свойства `curve_y`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9688046687ce94"></a>

### `set_curve_z(curve: Curve) → void`

[curve_texture.cpp, строка 267](../source/scene/21f089e57d0cef.html#f17)

Записывает значение свойства `curve_z`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7d868ff1a1cb4f"></a>

### `get_curve_z() → Curve`

[curve_texture.cpp, строка 354](../source/scene/21f089e57d0cef.html#f21)

Возвращает значение свойства `curve_z`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/curve_texture.cpp](../source/scene/21f089e57d0cef.html)
- [scene/resources/curve_texture.h](../source/scene/b5f5179635ebe3.html)
