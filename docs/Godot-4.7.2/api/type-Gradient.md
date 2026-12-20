# Gradient

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Gradient.xml)

Цветовой переход.

Этот ресурс описывает цветовой переход, определяя набор цветных точек и как интерполировать между ними.
См. также [Curve](type-Curve.md), который поддерживает более сложные методы смягчения, но не поддерживает цвета.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-6428d4298aca2d"></a>

### `add_point(offset: float, color: Color) → void`

[gradient.cpp, строка 167](../source/scene/aa8ebfd9abe3cd.html#f12)

Добавляет указанный цвет к градиенту с указанным смещением.

<a id="entry-add6bb03106f9d"></a>

### `get_color(point: int) → Color`

[gradient.cpp, строка 215](../source/scene/aa8ebfd9abe3cd.html#f18)

Возвращает цвет градиента в точке с индексом `point`.

<a id="entry-55a3cd55e93ad9"></a>

### `get_offset(point: int) → float`

[gradient.cpp, строка 202](../source/scene/aa8ebfd9abe3cd.html#f16)

Возвращает смещение цвета градиента в индексе `point`.

<a id="entry-2343ebf51d6402"></a>

### `get_point_count() → int`

[gradient.cpp, строка 221](../source/scene/aa8ebfd9abe3cd.html#f19)

Модификаторы `const`

Возвращает количество цветов в градиенте.

<a id="entry-3d229a5562e6fa"></a>

### `remove_point(point: int) → void`

[gradient.cpp, строка 177](../source/scene/aa8ebfd9abe3cd.html#f13)

Удаляет цвет в индексе `point`.

<a id="entry-e0d7b6901ef649"></a>

### `reverse() → void`

[gradient.cpp, строка 184](../source/scene/aa8ebfd9abe3cd.html#f14)

Переворачивает/зеркально отображает градиент.
**Примечание:** Этот метод зеркально отображает все точки вокруг середины градиента, что может привести к неожиданным результатам, если `interpolation_mode` установлен на `GRADIENT_INTERPOLATE_CONSTANT`.

<a id="entry-d8c3eb92f4ddb0"></a>

### `sample(offset: float) → Color`

Возвращает интерполированный цвет, заданный параметром `offset`. Значение `offset` должно находиться в диапазоне от `0.0` до `1.0` (включительно). Использование значения меньше `0.0` вернёт тот же цвет, что и `0.0`, а использование значения больше `1.0` вернёт тот же цвет, что и `1.0`. Если входное значение выходит за пределы этого диапазона, рассмотрите возможность использования `@GlobalScope.remap` для входного значения с выходными значениями `0.0` и `1.0`.

<a id="entry-9899723a31b980"></a>

### `set_color(point: int, color: Color) → void`

[gradient.cpp, строка 208](../source/scene/aa8ebfd9abe3cd.html#f17)

Устанавливает цвет градиента в индексе `point`.

<a id="entry-531189b13bae6a"></a>

### `set_offset(point: int, offset: float) → void`

[gradient.cpp, строка 194](../source/scene/aa8ebfd9abe3cd.html#f15)

Устанавливает смещение для цвета градиента в индексе `point`.

## Свойства

<a id="entry-fb4d58b5211f1e"></a>

### `colors`

Тип `PackedColorArray` · Запись `set_colors` · Чтение `get_colors` · По умолчанию `PackedColorArray(0, 0, 0, 1, 1, 1, 1, 1)`

Цвета градиента как [PackedColorArray](type-PackedColorArray.md).
**Примечание:** Установка этого свойства обновляет все цвета одновременно. Чтобы обновить любой цвет по отдельности, используйте `set_color`.

<a id="entry-a54e5a86d48d01"></a>

### `interpolation_color_space`

Тип `int` · Запись `set_interpolation_color_space` · Чтение `get_interpolation_color_space` · Перечисление `Gradient.ColorSpace` · По умолчанию `0`

Цветовое пространство, используемое для интерполяции между точками градиента. Оно не влияет на возвращаемые цвета, которые всегда будут использовать нелинейное кодирование sRGB.
**Примечание:** Этот параметр не оказывает никакого эффекта, если `interpolation_mode` установлено в `GRADIENT_INTERPOLATE_CONSTANT`.

<a id="entry-a72f6a5b57a452"></a>

### `interpolation_mode`

Тип `int` · Запись `set_interpolation_mode` · Чтение `get_interpolation_mode` · Перечисление `Gradient.InterpolationMode` · По умолчанию `0`

Алгоритм, используемый для интерполяции между точками градиента.

<a id="entry-926a573ca8c9d6"></a>

### `offsets`

Тип `PackedFloat32Array` · Запись `set_offsets` · Чтение `get_offsets` · По умолчанию `PackedFloat32Array(0, 1)`

Смещения градиента как [PackedFloat32Array](type-PackedFloat32Array.md).
**Примечание:** Установка этого свойства обновляет все смещения одновременно. Чтобы обновить любое смещение по отдельности, используйте `set_offset`.

## Константы и перечисления

<a id="entry-49a669a0578f9a"></a>

### `GRADIENT_INTERPOLATE_LINEAR`

Значение `0` · Перечисление `InterpolationMode`

Линейная интерполяция.

<a id="entry-6eac990bfd1a8a"></a>

### `GRADIENT_INTERPOLATE_CONSTANT`

Значение `1` · Перечисление `InterpolationMode`

Константная интерполяция, цвет резко меняется в каждой точке и остается однородным между ними. Это может привести к видимой алиасинге при использовании для градиентной текстуры в некоторых случаях.

<a id="entry-254fe3b4837c02"></a>

### `GRADIENT_INTERPOLATE_CUBIC`

Значение `2` · Перечисление `InterpolationMode`

Кубическая интерполяция.

<a id="entry-fbe340f6b584ab"></a>

### `GRADIENT_COLOR_SPACE_SRGB`

Значение `0` · Перечисление `ColorSpace`

Цветовое пространство sRGB.

<a id="entry-3e75099f2940d3"></a>

### `GRADIENT_COLOR_SPACE_LINEAR_SRGB`

Значение `1` · Перечисление `ColorSpace`

Линейное цветовое пространство sRGB.

<a id="entry-373213cb79e12f"></a>

### `GRADIENT_COLOR_SPACE_OKLAB`

Значение `2` · Перечисление `ColorSpace`

[Цветовое пространство Oklab](https://bottosson.github.io/posts/oklab/). Это цветовое пространство обеспечивает плавный и однородно выглядящий переход между цветами.

## Дополнительные методы в дампе Windows

<a id="entry-9704cb14226ea6"></a>

### `set_offsets(offsets: PackedFloat32Array) → void`

[gradient.cpp, строка 147](../source/scene/aa8ebfd9abe3cd.html#f10)

Записывает значение свойства `offsets`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3cb40ce910f18d"></a>

### `get_offsets() → PackedFloat32Array`

[gradient.cpp, строка 102](../source/scene/aa8ebfd9abe3cd.html#f4)

Возвращает значение свойства `offsets`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c0aabae229202"></a>

### `set_colors(colors: PackedColorArray) → void`

[gradient.cpp, строка 156](../source/scene/aa8ebfd9abe3cd.html#f11)

Записывает значение свойства `colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-75d22b69b77727"></a>

### `get_colors() → PackedColorArray`

[gradient.cpp, строка 111](../source/scene/aa8ebfd9abe3cd.html#f5)

Возвращает значение свойства `colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aacf47afcf7ef2"></a>

### `set_interpolation_mode(interpolation_mode: enum::Gradient.InterpolationMode) → void`

[gradient.cpp, строка 120](../source/scene/aa8ebfd9abe3cd.html#f6)

Записывает значение свойства `interpolation_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30764391737bdc"></a>

### `get_interpolation_mode() → enum::Gradient.InterpolationMode`

[gradient.cpp, строка 130](../source/scene/aa8ebfd9abe3cd.html#f7)

Возвращает значение свойства `interpolation_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a641c16bfeeaac"></a>

### `set_interpolation_color_space(interpolation_color_space: enum::Gradient.ColorSpace) → void`

[gradient.cpp, строка 134](../source/scene/aa8ebfd9abe3cd.html#f8)

Записывает значение свойства `interpolation_color_space`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a7dcd943f619ef"></a>

### `get_interpolation_color_space() → enum::Gradient.ColorSpace`

[gradient.cpp, строка 143](../source/scene/aa8ebfd9abe3cd.html#f9)

Возвращает значение свойства `interpolation_color_space`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/gradient.cpp](../source/scene/aa8ebfd9abe3cd.html)
- [scene/resources/gradient.h](../source/scene/03b70f6787559d.html)
