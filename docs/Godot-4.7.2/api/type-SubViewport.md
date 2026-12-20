# SubViewport

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SubViewport.xml)

Интерфейс к игровому миру, который не создает окно и не выводит изображение на экран напрямую.

[SubViewport](type-SubViewport.md) Изолирует прямоугольную область сцены для независимого отображения. Это можно использовать, например, для отображения пользовательского интерфейса в трехмерном пространстве.
**Примечание:** [SubViewport](type-SubViewport.md) — это [Viewport](type-Viewport.md), который не является [Window](type-Window.md), т. е. он сам по себе ничего не рисует. Чтобы что-либо отобразить, [SubViewport](type-SubViewport.md) должен иметь ненулевой размер и быть либо помещен в [SubViewportContainer](type-SubViewportContainer.md), либо назначен [ViewportTexture](type-ViewportTexture.md).
**Примечание:** [InputEvent](type-InputEvent.md) по умолчанию не передаются в автономный [SubViewport](type-SubViewport.md). Чтобы обеспечить распространение [InputEvent](type-InputEvent.md), [SubViewport](type-SubViewport.md) можно поместить внутрь [SubViewportContainer](type-SubViewportContainer.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Viewports](../manual/tutorials/rendering/viewports.html)
- [Viewport and canvas transforms](../manual/tutorials/2d/2d_transforms.html)
- [GUI in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2807)
- [3D in 2D Viewport Demo](https://godotengine.org/asset-library/asset/2804)
- [2D in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2803)
- [Screen Capture Demo](https://godotengine.org/asset-library/asset/2808)
- [Dynamic Split Screen Demo](https://godotengine.org/asset-library/asset/2806)
- [3D Resolution Scaling Demo](https://godotengine.org/asset-library/asset/2805)

## Свойства

<a id="entry-bffed96760e964"></a>

### `render_target_clear_mode`

Тип `int` · Запись `set_clear_mode` · Чтение `get_clear_mode` · Перечисление `SubViewport.ClearMode` · По умолчанию `0`

Режим очистки, когда в качестве цели рендеринга используется подокно просмотра.
**Примечание:** Это свойство предназначено для использования в 2D.

<a id="entry-115c45cfc02239"></a>

### `render_target_update_mode`

Тип `int` · Запись `set_update_mode` · Чтение `get_update_mode` · Перечисление `SubViewport.UpdateMode` · По умолчанию `2`

Режим обновления, когда в качестве цели рендеринга используется подокно просмотра.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2i` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2i(512, 512)`

Ширина и высота подокна просмотра. Должны быть установлены на значение больше или равное 2 пикселям в обоих сторонах. В противном случае ничего не будет отображено.
**Примечание:** Если родительский узел — [SubViewportContainer](type-SubViewportContainer.md), а его `SubViewportContainer.stretch` — `true`, размер окна просмотра нельзя изменить вручную.

<a id="entry-d2b1efe05ba7e5"></a>

### `size_2d_override`

Тип `Vector2i` · Запись `set_size_2d_override` · Чтение `get_size_2d_override` · По умолчанию `Vector2i(0, 0)`

Переопределение размера 2D подокна просмотра. Если ширина или высота равна `0`, переопределение отключено.

<a id="entry-0e1df79ac414b5"></a>

### `size_2d_override_stretch`

Тип `bool` · Запись `set_size_2d_override_stretch` · Чтение `is_size_2d_override_stretch_enabled` · По умолчанию `false`

Если `true`, переопределение размера 2D также влияет на растяжение.

<a id="entry-3bf722ef561473"></a>

### `view_count`

Тип `int` · Запись `set_view_count` · Чтение `get_view_count` · По умолчанию `1`

Количество слоёв представления, в которые мы выполняем рендеринг. Установите это значение в `2`, чтобы включить стереорендеринг.

## Константы и перечисления

<a id="entry-f8d02e63ef0195"></a>

### `CLEAR_MODE_ALWAYS`

Значение `0` · Перечисление `ClearMode`

Всегда очищайте цель рендеринга перед рисованием.

<a id="entry-81553435e77e0c"></a>

### `CLEAR_MODE_NEVER`

Значение `1` · Перечисление `ClearMode`

Никогда не очищайте цель рендеринга.

<a id="entry-58826b63f988b6"></a>

### `CLEAR_MODE_ONCE`

Значение `2` · Перечисление `ClearMode`

Очистите цель рендеринга на следующем кадре, затем переключитесь на `CLEAR_MODE_NEVER`.

<a id="entry-f3991dc14e863a"></a>

### `UPDATE_DISABLED`

Значение `0` · Перечисление `UpdateMode`

Не обновляйте цель рендеринга.

<a id="entry-567a802b53c613"></a>

### `UPDATE_ONCE`

Значение `1` · Перечисление `UpdateMode`

Обновите цель рендеринга один раз, затем переключитесь на `UPDATE_DISABLED`.

<a id="entry-caf423951eedf5"></a>

### `UPDATE_WHEN_VISIBLE`

Значение `2` · Перечисление `UpdateMode`

Обновлять цель рендеринга только тогда, когда он виден. Это значение по умолчанию.

<a id="entry-bcfe88b97c332b"></a>

### `UPDATE_WHEN_PARENT_VISIBLE`

Значение `3` · Перечисление `UpdateMode`

Обновляйте цель рендеринга только тогда, когда его родительский объект виден.

<a id="entry-9b371c250789b5"></a>

### `UPDATE_ALWAYS`

Значение `4` · Перечисление `UpdateMode`

Всегда обновляйте цель рендеринга.

## Дополнительные методы в дампе Windows

<a id="entry-711be3c344d5c7"></a>

### `set_size(size: Vector2i) → void`

[viewport.cpp, строка 5611](../source/scene/7d37141bff1285.html#f276)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-99ef2bd0fa3bb0"></a>

### `get_size() → Vector2i`

[viewport.cpp, строка 5640](../source/scene/7d37141bff1285.html#f279)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1d6f3a42e78c2c"></a>

### `set_size_2d_override(size: Vector2i) → void`

[viewport.cpp, строка 5658](../source/scene/7d37141bff1285.html#f282)

Записывает значение свойства `size_2d_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c504ac8922b91"></a>

### `get_size_2d_override() → Vector2i`

[viewport.cpp, строка 5663](../source/scene/7d37141bff1285.html#f283)

Возвращает значение свойства `size_2d_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9823627746d09d"></a>

### `set_size_2d_override_stretch(enable: bool) → void`

[viewport.cpp, строка 5671](../source/scene/7d37141bff1285.html#f284)

Записывает значение свойства `size_2d_override_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-11b317017a6837"></a>

### `is_size_2d_override_stretch_enabled() → bool`

[viewport.cpp, строка 5681](../source/scene/7d37141bff1285.html#f285)

Возвращает значение свойства `size_2d_override_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05df611c5c533b"></a>

### `set_view_count(view_count: int) → void`

[viewport.cpp, строка 5645](../source/scene/7d37141bff1285.html#f280)

Записывает значение свойства `view_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-56f0bab8a9292b"></a>

### `get_view_count() → int`

[viewport.cpp, строка 5652](../source/scene/7d37141bff1285.html#f281)

Возвращает значение свойства `view_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8edee2cb410e4f"></a>

### `set_update_mode(mode: enum::SubViewport.UpdateMode) → void`

[viewport.cpp, строка 5686](../source/scene/7d37141bff1285.html#f286)

Записывает значение свойства `render_target_update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c4136d46cfc57"></a>

### `get_update_mode() → enum::SubViewport.UpdateMode`

[viewport.cpp, строка 5692](../source/scene/7d37141bff1285.html#f287)

Возвращает значение свойства `render_target_update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6b7c84bd592277"></a>

### `set_clear_mode(mode: enum::SubViewport.ClearMode) → void`

[viewport.cpp, строка 5697](../source/scene/7d37141bff1285.html#f288)

Записывает значение свойства `render_target_clear_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abe2f6afe33214"></a>

### `get_clear_mode() → enum::SubViewport.ClearMode`

[viewport.cpp, строка 5703](../source/scene/7d37141bff1285.html#f289)

Возвращает значение свойства `render_target_clear_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/viewport.cpp](../source/scene/7d37141bff1285.html)
- [scene/main/viewport.h](../source/scene/bb1ece4037c243.html)
