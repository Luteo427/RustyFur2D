# GradientTexture2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GradientTexture2D.xml)

2D-текстура, создающая узор с цветами, полученными из [Gradient](type-Gradient.md).

2D-текстура, которая получает цвета из [Gradient](type-Gradient.md) для заполнения данных текстуры. Эта текстура способна преобразовывать цветовой переход в различные узоры, такие как линейный или радиальный градиент. Текстура заполняется путем интерполяции цветов, начиная со смещений `fill_from` до `fill_to` по умолчанию, но градиентную заливку можно повторять, чтобы покрыть всю текстуру. 
Градиент выбирается индивидуально для каждого пикселя, поэтому он не обязательно представляет собой точную копию градиента (см. `width` и `height`). См. также [GradientTexture1D](type-GradientTexture1D.md), [CurveTexture](type-CurveTexture.md) и [CurveXYZTexture](type-CurveXYZTexture.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c683efe7fb6ba6"></a>

### `fill`

Тип `int` · Запись `set_fill` · Чтение `get_fill` · Перечисление `GradientTexture2D.Fill` · По умолчанию `0`

Тип заливки градиента.

<a id="entry-24cd9adec6e29c"></a>

### `fill_from`

Тип `Vector2` · Запись `set_fill_from` · Чтение `get_fill_from` · По умолчанию `Vector2(0, 0)`

Начальное смещение, используемое для заполнения текстуры, указанной в UV-координатах.

<a id="entry-6956ce645b8443"></a>

### `fill_to`

Тип `Vector2` · Запись `set_fill_to` · Чтение `get_fill_to` · По умолчанию `Vector2(1, 0)`

Конечное смещение, используемое для заполнения текстуры, указанной в UV-координатах.

<a id="entry-5e56ff836f8eb9"></a>

### `gradient`

Тип `Gradient` · Запись `set_gradient` · Чтение `get_gradient`

[Gradient](type-Gradient.md), используемый для заливки текстуры.

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `int` · Запись `set_height` · Чтение `get_height` · По умолчанию `64`

Количество вертикальных цветовых образцов, которые будут получены из [Gradient](type-Gradient.md), которое также представляет высоту текстуры.

<a id="entry-9938709eb7db7d"></a>

### `repeat`

Тип `int` · Запись `set_repeat` · Чтение `get_repeat` · Перечисление `GradientTexture2D.Repeat` · По умолчанию `0`

Тип повторения градиента.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для GradientTexture2D.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-025799a412afc0"></a>

### `use_hdr`

Тип `bool` · Запись `set_use_hdr` · Чтение `is_using_hdr` · По умолчанию `false`

Если `true`, сгенерированная текстура будет поддерживать высокий динамический диапазон (формат `Image.FORMAT_RGBAF`). Это позволяет работать эффектам свечения, если `Environment.glow_enabled` имеет значение `true`. Если `false`, сгенерированная текстура будет использовать низкий динамический диапазон; слишком яркие цвета будут ограничены (формат `Image.FORMAT_RGBA8`).

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `int` · Запись `set_width` · Чтение `get_width` · По умолчанию `64`

Количество горизонтальных цветовых образцов, которые будут получены из [Gradient](type-Gradient.md), которое также представляет ширину текстуры.

## Константы и перечисления

<a id="entry-842a81fa25eff8"></a>

### `FILL_LINEAR`

Значение `0` · Перечисление `Fill`

Цвета линейно интерполируются по прямой линии.

<a id="entry-e675de2c1e43e1"></a>

### `FILL_RADIAL`

Значение `1` · Перечисление `Fill`

Цвета линейно интерполируются по круговому шаблону.

<a id="entry-f36cb4c389acf4"></a>

### `FILL_SQUARE`

Значение `2` · Перечисление `Fill`

Цвета линейно интерполируются в квадратный узор.

<a id="entry-800f7241f34c13"></a>

### `FILL_CONIC`

Значение `3` · Перечисление `Fill`

Цвета интерполируются линейно по конусообразной схеме.

<a id="entry-26a281f96f20d9"></a>

### `REPEAT_NONE`

Значение `0` · Перечисление `Repeat`

Градиентная заливка ограничена диапазоном, определяемым смещениями `fill_from` – `fill_to`.

<a id="entry-b48d76eb1f42c0"></a>

### `REPEAT`

Значение `1` · Перечисление `Repeat`

Текстура заполняется, начиная со смещений `fill_from` до `fill_to`, повторяя один и тот же узор в обоих направлениях.

<a id="entry-4c20a92ce9e5d4"></a>

### `REPEAT_MIRROR`

Значение `2` · Перечисление `Repeat`

Текстура заполняется, начиная со смещений `fill_from` до `fill_to`, зеркально отображая узор в обоих направлениях.

## Дополнительные методы в дампе Windows

<a id="entry-ef6159302220d6"></a>

### `set_gradient(gradient: Gradient) → void`

[gradient_texture.cpp, строка 204](../source/scene/07c3cddd567720.html#f16)

Записывает значение свойства `gradient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1226d50aef0564"></a>

### `get_gradient() → Gradient`

[gradient_texture.cpp, строка 219](../source/scene/07c3cddd567720.html#f17)

Возвращает значение свойства `gradient`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc67f80791973"></a>

### `set_width(width: int) → void`

[gradient_texture.cpp, строка 328](../source/scene/07c3cddd567720.html#f21)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e0e7b2f4a498f"></a>

### `set_height(height: int) → void`

[gradient_texture.cpp, строка 339](../source/scene/07c3cddd567720.html#f23)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ab7e30e98d0255"></a>

### `set_use_hdr(enabled: bool) → void`

[gradient_texture.cpp, строка 349](../source/scene/07c3cddd567720.html#f25)

Записывает значение свойства `use_hdr`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-352790ff8436e4"></a>

### `is_using_hdr() → bool`

[gradient_texture.cpp, строка 359](../source/scene/07c3cddd567720.html#f26)

Возвращает значение свойства `use_hdr`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3bb219478cf2db"></a>

### `set_fill(fill: enum::GradientTexture2D.Fill) → void`

[gradient_texture.cpp, строка 383](../source/scene/07c3cddd567720.html#f31)

Записывает значение свойства `fill`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1d258d731d54d"></a>

### `get_fill() → enum::GradientTexture2D.Fill`

[gradient_texture.cpp, строка 389](../source/scene/07c3cddd567720.html#f32)

Возвращает значение свойства `fill`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb93c95c497cbe"></a>

### `set_fill_from(fill_from: Vector2) → void`

[gradient_texture.cpp, строка 363](../source/scene/07c3cddd567720.html#f27)

Записывает значение свойства `fill_from`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-548292fcd26e5d"></a>

### `get_fill_from() → Vector2`

[gradient_texture.cpp, строка 369](../source/scene/07c3cddd567720.html#f28)

Возвращает значение свойства `fill_from`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8333ef267783be"></a>

### `set_fill_to(fill_to: Vector2) → void`

[gradient_texture.cpp, строка 373](../source/scene/07c3cddd567720.html#f29)

Записывает значение свойства `fill_to`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-39b1626b0758dc"></a>

### `get_fill_to() → Vector2`

[gradient_texture.cpp, строка 379](../source/scene/07c3cddd567720.html#f30)

Возвращает значение свойства `fill_to`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dba75b41083fcd"></a>

### `set_repeat(repeat: enum::GradientTexture2D.Repeat) → void`

[gradient_texture.cpp, строка 393](../source/scene/07c3cddd567720.html#f33)

Записывает значение свойства `repeat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-253367c4028e8c"></a>

### `get_repeat() → enum::GradientTexture2D.Repeat`

[gradient_texture.cpp, строка 399](../source/scene/07c3cddd567720.html#f34)

Возвращает значение свойства `repeat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/gradient_texture.cpp](../source/scene/07c3cddd567720.html)
- [scene/resources/gradient_texture.h](../source/scene/1f9e366bd3aad8.html)
