# CurveTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CurveTexture.xml)

Одномерная текстура, в которой яркость пикселей соответствует точкам на кривой.

1D-текстура, где яркость пикселей соответствует точкам на единичном ресурсе [Curve](type-Curve.md), либо в оттенках серого, либо в красном цвете. Это визуальное представление упрощает задачу сохранения кривых в виде файлов изображений.
Если вам нужно сохранить до 3 кривых в одной текстуре, используйте вместо этого [CurveXYZTexture](type-CurveXYZTexture.md). См. также [GradientTexture1D](type-GradientTexture1D.md) и [GradientTexture2D](type-GradientTexture2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7566e9fcbcbcf8"></a>

### `curve`

Тип `Curve` · Запись `set_curve` · Чтение `get_curve`

[Curve](type-Curve.md), которая отображается на текстуре. Должна быть единицей [Curve](type-Curve.md).

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для CurveTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-24949b12e54021"></a>

### `texture_mode`

Тип `int` · Запись `set_texture_mode` · Чтение `get_texture_mode` · Перечисление `CurveTexture.TextureMode` · По умолчанию `0`

Формат, в котором должна быть сгенерирована текстура. При передаче CurveTexture в качестве входных данных в [Shader](type-Shader.md) это может потребоваться скорректировать.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `int` · Запись `set_width` · Чтение `get_width` · По умолчанию `256`

Ширина текстуры (в пикселях). Более высокие значения позволяют лучше представлять высокочастотные данные (например, резкие изменения направления) за счет увеличения времени генерации и использования памяти.

## Константы и перечисления

<a id="entry-fd9a9ae34fcbb2"></a>

### `TEXTURE_MODE_RGB`

Значение `0` · Перечисление `TextureMode`

Сохраните кривую равномерно по красному, зеленому и синему каналам. Это использует больше видеопамяти, но более совместимо с шейдерами, которые считывают только значения зеленого и синего.

<a id="entry-d8147abe790d93"></a>

### `TEXTURE_MODE_RED`

Значение `1` · Перечисление `TextureMode`

Сохраняйте кривую только в красном канале. Это экономит видеопамять, но некоторые пользовательские шейдеры могут не работать с этим.

## Дополнительные методы в дампе Windows

<a id="entry-6bc67f80791973"></a>

### `set_width(width: int) → void`

[curve_texture.cpp, строка 54](../source/scene/21f089e57d0cef.html#f1)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3633276b1e1590"></a>

### `set_curve(curve: Curve) → void`

[curve_texture.cpp, строка 81](../source/scene/21f089e57d0cef.html#f4)

Записывает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-386196df1db96d"></a>

### `get_curve() → Curve`

[curve_texture.cpp, строка 147](../source/scene/21f089e57d0cef.html#f6)

Возвращает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15b1ebd98ecbbf"></a>

### `set_texture_mode(texture_mode: enum::CurveTexture.TextureMode) → void`

[curve_texture.cpp, строка 151](../source/scene/21f089e57d0cef.html#f7)

Записывает значение свойства `texture_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d58c2d1f93f055"></a>

### `get_texture_mode() → enum::CurveTexture.TextureMode`

[curve_texture.cpp, строка 159](../source/scene/21f089e57d0cef.html#f8)

Возвращает значение свойства `texture_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/curve_texture.cpp](../source/scene/21f089e57d0cef.html)
- [scene/resources/curve_texture.h](../source/scene/b5f5179635ebe3.html)
