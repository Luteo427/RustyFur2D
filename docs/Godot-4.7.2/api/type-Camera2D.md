# Camera2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Camera2D.xml)

Узел камеры для двумерных сцен.

Узел камеры для 2D-сцен. Он заставляет экран (текущий слой) прокручиваться вслед за этим узлом. Это упрощает (и ускоряет) программирование прокручиваемых сцен, чем ручное изменение положения узлов на основе [CanvasItem](type-CanvasItem.md).
Камеры регистрируются в ближайшем узле [Viewport](type-Viewport.md) (при подъеме по дереву). Для каждого окна просмотра может быть активна только одна камера. Если при подъеме по дереву нет доступного окна просмотра, камера зарегистрируется в глобальном окне просмотра.
Этот узел предназначен для простого помощника, чтобы все работало быстро, но может потребоваться больше функциональности для изменения того, как работает камера. Чтобы создать свой собственный узел камеры, унаследуйте его от [Node2D](type-Node2D.md) и измените преобразование холста, установив `Viewport.canvas_transform` в [Viewport](type-Viewport.md) (вы можете получить текущий [Viewport](type-Viewport.md) с помощью `Node.get_viewport`). 
Обратите внимание, что `Node2D.global_position` узла [Camera2D](type-Camera2D.md) не отображает фактическое положение экрана, которое может отличаться из-за примененного сглаживания или ограничений по перемещению. Вы можете использовать `get_screen_center_position` для получения реального положения. То же самое касается `Node2D.global_rotation` узла, которое может отличаться из-за примененного сглаживания вращения. Вы можете использовать `get_screen_rotation` для получения текущего поворота экрана.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Platformer Demo](https://godotengine.org/asset-library/asset/2727)
- [2D Isometric Demo](https://godotengine.org/asset-library/asset/2718)

## Методы

<a id="entry-29d392b0164e6a"></a>

### `align() → void`

[camera_2d.cpp, строка 678](../source/scene/50009c888f4511.html#f35)

Выравнивает камеру по отслеживаемому узлу.
**Примечание:** Вызов `force_update_scroll` после этого метода не требуется.

<a id="entry-200306bee6c8a3"></a>

### `force_update_scroll() → void`

[camera_2d.cpp, строка 669](../source/scene/50009c888f4511.html#f33)

Заставляет камеру немедленно обновить прокрутку.

<a id="entry-854fbbcb9f4aef"></a>

### `get_drag_margin(margin: int) → float`

[camera_2d.cpp, строка 660](../source/scene/50009c888f4511.html#f31)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает указанное поле `Side`. См. также `drag_bottom_margin`, `drag_top_margin`, `drag_left_margin` и `drag_right_margin`.

<a id="entry-5f1fc8e6b0bcad"></a>

### `get_limit(margin: int) → int`

[camera_2d.cpp, строка 634](../source/scene/50009c888f4511.html#f27)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает лимит камеры для указанного `Side`. См. также `limit_bottom`, `limit_top`, `limit_left` и `limit_right`.

<a id="entry-d87d6e2f836c00"></a>

### `get_screen_center_position() → Vector2`

Модификаторы `const`

Возвращает центр экрана с точки зрения этой камеры в глобальных координатах.
**Примечание:** Точное целевое положение камеры может отличаться. См. `get_target_position`.

<a id="entry-4ac439cf3e6d40"></a>

### `get_screen_rotation() → float`

[camera_2d.cpp, строка 741](../source/scene/50009c888f4511.html#f43)

Модификаторы `const`

Возвращает текущий поворот экрана с точки зрения этой камеры.
**Примечание:** Поворот экрана может отличаться от `Node2D.global_rotation`, если камера вращается плавно из-за `rotation_smoothing_enabled`.

<a id="entry-c37739a06a3bc7"></a>

### `get_target_position() → Vector2`

Модификаторы `const`

Возвращает целевое положение этой камеры в глобальных координатах.
**Примечание:** Возвращаемое значение не совпадает с `Node2D.global_position`, так как на него влияют свойства перетаскивания. Оно также не совпадает с текущим положением, если `position_smoothing_enabled` равно `true` (см. `get_screen_center_position`).

<a id="entry-89d63b612c598d"></a>

### `is_current() → bool`

[camera_2d.cpp, строка 612](../source/scene/50009c888f4511.html#f25)

Модификаторы `const`

Возвращает `true`, если эта [Camera2D](type-Camera2D.md) является активной камерой (см. `Viewport.get_camera_2d`).

<a id="entry-e8366c52d808f1"></a>

### `make_current() → void`

[camera_2d.cpp, строка 587](../source/scene/50009c888f4511.html#f23)

Делает [Camera2D](type-Camera2D.md) текущей активной камерой. `enabled` должно быть `true`.

<a id="entry-73ea5b806a5e36"></a>

### `reset_smoothing() → void`

[camera_2d.cpp, строка 673](../source/scene/50009c888f4511.html#f34)

Устанавливает положение камеры немедленно в текущее место назначения сглаживания.
Этот метод не имеет эффекта, если `position_smoothing_enabled` имеет значение `false`.

<a id="entry-db59b60e435cfb"></a>

### `set_drag_margin(margin: int, drag_margin: float) → void`

[camera_2d.cpp, строка 651](../source/scene/50009c888f4511.html#f30)

Аргумент `margin` · Перечисление `Side`

Устанавливает указанное поле `Side`. См. также `drag_bottom_margin`, `drag_top_margin`, `drag_left_margin` и `drag_right_margin`.

<a id="entry-e73afb118f7c90"></a>

### `set_limit(margin: int, limit: int) → void`

[camera_2d.cpp, строка 623](../source/scene/50009c888f4511.html#f26)

Аргумент `margin` · Перечисление `Side`

Устанавливает ограничение камеры для указанного `Side`. См. также `limit_bottom`, `limit_top`, `limit_left` и `limit_right`.

## Свойства

<a id="entry-6e16c99b398035"></a>

### `anchor_mode`

Тип `int` · Запись `set_anchor_mode` · Чтение `get_anchor_mode` · Перечисление `Camera2D.AnchorMode` · По умолчанию `1`

Точка привязки Camera2D.

<a id="entry-d27e7d3530232d"></a>

### `custom_viewport`

Тип `Node` · Запись `set_custom_viewport` · Чтение `get_custom_viewport`

Пользовательский узел [Viewport](type-Viewport.md), прикрепленный к [Camera2D](type-Camera2D.md). Если `null` или не является [Viewport](type-Viewport.md), вместо этого используется viewport по умолчанию.

<a id="entry-00f98ac6e97528"></a>

### `drag_bottom_margin`

Тип `float` · Запись `set_drag_margin` · Чтение `get_drag_margin` · По умолчанию `0.2`

Нижнее поле, необходимое для перетаскивания камеры. Значение `1` заставляет камеру двигаться только при достижении нижнего края экрана.

<a id="entry-5f1e9e71a1d85e"></a>

### `drag_horizontal_enabled`

Тип `bool` · Запись `set_drag_horizontal_enabled` · Чтение `is_drag_horizontal_enabled` · По умолчанию `false`

Если `true`, камера движется только при достижении горизонтальных (левых и правых) границ перетаскивания. Если `false`, камера движется горизонтально независимо от границ.

<a id="entry-1ba4ea0e73ed68"></a>

### `drag_horizontal_offset`

Тип `float` · Запись `set_drag_horizontal_offset` · Чтение `get_drag_horizontal_offset` · По умолчанию `0.0`

Относительное горизонтальное смещение перетаскивания камеры между правым (`-1`) и левым (`1`) полями перетаскивания.
**Примечание:** Используется для установки начального горизонтального смещения перетаскивания; определения текущего смещения; или принудительного задания текущего смещения. Оно не обновляется автоматически, когда `drag_horizontal_enabled` имеет значение `true` или поля перетаскивания изменяются.

<a id="entry-9dd1d42a5422df"></a>

### `drag_left_margin`

Тип `float` · Запись `set_drag_margin` · Чтение `get_drag_margin` · По умолчанию `0.2`

Левое поле, необходимое для перетаскивания камеры. Значение `1` заставляет камеру двигаться только при достижении левого края экрана.

<a id="entry-38d9a2a56e6f8e"></a>

### `drag_right_margin`

Тип `float` · Запись `set_drag_margin` · Чтение `get_drag_margin` · По умолчанию `0.2`

Правое поле, необходимое для перетаскивания камеры. Значение `1` заставляет камеру двигаться только при достижении правого края экрана.

<a id="entry-14732665778fee"></a>

### `drag_top_margin`

Тип `float` · Запись `set_drag_margin` · Чтение `get_drag_margin` · По умолчанию `0.2`

Верхнее поле, необходимое для перемещения камеры. Значение `1` заставляет камеру двигаться только при достижении верхнего края экрана.

<a id="entry-08dedcb3762844"></a>

### `drag_vertical_enabled`

Тип `bool` · Запись `set_drag_vertical_enabled` · Чтение `is_drag_vertical_enabled` · По умолчанию `false`

Если `true`, камера движется только при достижении вертикальных (верхних и нижних) границ перетаскивания. Если `false`, камера движется вертикально независимо от границ перетаскивания.

<a id="entry-c62e83f7e9ae9c"></a>

### `drag_vertical_offset`

Тип `float` · Запись `set_drag_vertical_offset` · Чтение `get_drag_vertical_offset` · По умолчанию `0.0`

Относительное вертикальное смещение перетаскивания камеры между нижним (`-1`) и верхним (`1`) полями перетаскивания.
**Примечание:** Используется для установки начального вертикального смещения перетаскивания; определения текущего смещения; или принудительного задания текущего смещения. Оно не обновляется автоматически, когда `drag_vertical_enabled` имеет значение `true` или поля перетаскивания изменяются.

<a id="entry-167cedf45e9e4b"></a>

### `editor_draw_drag_margin`

Тип `bool` · Запись `set_margin_drawing_enabled` · Чтение `is_margin_drawing_enabled` · По умолчанию `false`

Если `true`, рисует прямоугольник перетаскиваемого поля камеры в редакторе.

<a id="entry-7be3b67a862083"></a>

### `editor_draw_limits`

Тип `bool` · Запись `set_limit_drawing_enabled` · Чтение `is_limit_drawing_enabled` · По умолчанию `false`

Если `true`, рисует прямоугольник границ камеры в редакторе.

<a id="entry-6b3c3eebcac063"></a>

### `editor_draw_screen`

Тип `bool` · Запись `set_screen_drawing_enabled` · Чтение `is_screen_drawing_enabled` · По умолчанию `true`

Если `true`, рисует прямоугольник экрана камеры в редакторе.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Управляет тем, может ли камера быть активной или нет. Если `true`, [Camera2D](type-Camera2D.md) станет основной камерой, когда она войдет в дерево сцены и в данный момент нет активной камеры (см. `Viewport.get_camera_2d`).
Когда камера в данный момент активна и `enabled` установлен на `false`, следующая включенная [Camera2D](type-Camera2D.md) в дереве сцены станет активной.

<a id="entry-46d88c2abe3786"></a>

### `ignore_rotation`

Тип `bool` · Запись `set_ignore_rotation` · Чтение `is_ignoring_rotation` · По умолчанию `true`

Если `true`, на визуализируемый вид камеры не влияют ее `Node2D.rotation` и `Node2D.global_rotation`.

<a id="entry-c3fcb33a938623"></a>

### `limit_bottom`

Тип `int` · Запись `set_limit` · Чтение `get_limit` · По умолчанию `10000000`

Нижний предел прокрутки в пикселях. Камера останавливается при достижении этого значения, но `offset` может вывести вид за пределы предела.

<a id="entry-fc9eda15c0824a"></a>

### `limit_enabled`

Тип `bool` · Запись `set_limit_enabled` · Чтение `is_limit_enabled` · По умолчанию `true`

Если `true`, ограничения будут включены. Отключение этого позволит камере фокусироваться в любом месте, когда четыре свойства `limit_*` работать не будут.

<a id="entry-2e1e99aa37e6eb"></a>

### `limit_left`

Тип `int` · Запись `set_limit` · Чтение `get_limit` · По умолчанию `-10000000`

Предел прокрутки слева в пикселях. Камера останавливается при достижении этого значения, но `offset` может вывести вид за пределы предела.

<a id="entry-bfd3a467aed4a1"></a>

### `limit_right`

Тип `int` · Запись `set_limit` · Чтение `get_limit` · По умолчанию `10000000`

Предел прокрутки вправо в пикселях. Камера останавливается при достижении этого значения, но `offset` может вывести вид за пределы предела.

<a id="entry-b98d906076776e"></a>

### `limit_smoothed`

Тип `bool` · Запись `set_limit_smoothing_enabled` · Чтение `is_limit_smoothing_enabled` · По умолчанию `false`

Если `true`, камера плавно останавливается при достижении своих пределов.
Это свойство не имеет эффекта, если `position_smoothing_enabled` равно `false`.
**Примечание:** Чтобы немедленно обновить положение камеры, чтобы оно находилось в пределах ограничений без сглаживания, даже если эта настройка включена, вызовите `reset_smoothing`.

<a id="entry-e0edc043fa3ff0"></a>

### `limit_top`

Тип `int` · Запись `set_limit` · Чтение `get_limit` · По умолчанию `-10000000`

Верхний предел прокрутки в пикселях. Камера останавливается при достижении этого значения, но `offset` может вывести вид за пределы предела.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Относительное смещение камеры. Полезно для осмотра или анимации дрожания камеры. Смещенная камера может выходить за пределы, определенные в `limit_top`, `limit_bottom`, `limit_left` и `limit_right`.

<a id="entry-f14689d7b9262f"></a>

### `position_smoothing_enabled`

Тип `bool` · Запись `set_position_smoothing_enabled` · Чтение `is_position_smoothing_enabled` · По умолчанию `false`

Если `true`, вид камеры плавно перемещается к целевой позиции со скоростью `position_smoothing_speed`.

<a id="entry-e5d52d4d337f8b"></a>

### `position_smoothing_speed`

Тип `float` · Запись `set_position_smoothing_speed` · Чтение `get_position_smoothing_speed` · По умолчанию `5.0`

Скорость эффекта сглаживания камеры в пикселях в секунду, когда `position_smoothing_enabled` имеет значение `true`.

<a id="entry-6871a351910038"></a>

### `process_callback`

Тип `int` · Запись `set_process_callback` · Чтение `get_process_callback` · Перечисление `Camera2D.Camera2DProcessCallback` · По умолчанию `1`

Обратный вызов процесса камеры.

<a id="entry-a55508fef9a9b0"></a>

### `rotation_smoothing_enabled`

Тип `bool` · Запись `set_rotation_smoothing_enabled` · Чтение `is_rotation_smoothing_enabled` · По умолчанию `false`

Если `true`, вид камеры плавно вращается с помощью асимптотического сглаживания, чтобы совпасть с целевым вращением на `rotation_smoothing_speed`.
**Примечание:** Это свойство не имеет эффекта, если `ignore_rotation` равно `true`.

<a id="entry-a11945645bb047"></a>

### `rotation_smoothing_speed`

Тип `float` · Запись `set_rotation_smoothing_speed` · Чтение `get_rotation_smoothing_speed` · По умолчанию `5.0`

Угловая асимптотическая скорость эффекта сглаживания вращения камеры, когда `rotation_smoothing_enabled` имеет значение `true`.

<a id="entry-0b390e4d8567f6"></a>

### `zoom`

Тип `Vector2` · Запись `set_zoom` · Чтение `get_zoom` · По умолчанию `Vector2(1, 1)`

Масштаб камеры. Более высокие значения соответствуют большему масштабу. Например, масштаб `Vector2(2.0, 2.0)` будет вдвое больше по каждой оси (область обзора в четыре раза меньше). Напротив, масштаб `Vector2(0.5, 0.5)` будет вдвое меньше по каждой оси (область обзора в четыре раза больше). Компоненты X и Y, как правило, всегда должны иметь одинаковое значение, если только вы не хотите растянуть поле обзора камеры.
**Примечание:** `FontFile.oversampling` *не* учитывает масштаб [Camera2D](type-Camera2D.md). Это означает, что увеличение/уменьшение масштаба приведёт к размытию или пикселизации растровых и растровых (не MSDF) динамических шрифтов, если только шрифт не является частью [CanvasLayer](type-CanvasLayer.md), который игнорирует масштаб камеры. Чтобы текст оставался чётким независимо от масштаба, можно включить отображение шрифтов MSDF, включив `ProjectSettings.gui/theme/default_font_multichannel_signed_distance_field` (применяется только к шрифту проекта по умолчанию) или включив **Multichannel Signed Distance Field** в параметрах импорта DynamicFont для пользовательских шрифтов. Для системных шрифтов `SystemFont.multichannel_signed_distance_field` можно включить в инспекторе.

## Константы и перечисления

<a id="entry-7d87c47f15a917"></a>

### `ANCHOR_MODE_FIXED_TOP_LEFT`

Значение `0` · Перечисление `AnchorMode`

Положение камеры фиксировано таким образом, что верхний левый угол всегда находится в начале координат.

<a id="entry-6e276c4e903a0d"></a>

### `ANCHOR_MODE_DRAG_CENTER`

Значение `1` · Перечисление `AnchorMode`

Положение камеры учитывает вертикальное/горизонтальное смещение и размер экрана.

<a id="entry-78f235e9cccff2"></a>

### `CAMERA2D_PROCESS_PHYSICS`

Значение `0` · Перечисление `Camera2DProcessCallback`

Камера обновляется во время физических кадров (см. `Node.NOTIFICATION_INTERNAL_PHYSICS_PROCESS`).

<a id="entry-9442118277f029"></a>

### `CAMERA2D_PROCESS_IDLE`

Значение `1` · Перечисление `Camera2DProcessCallback`

Камера обновляется во время обработки кадров (см. `Node.NOTIFICATION_INTERNAL_PROCESS`).

## Дополнительные методы в дампе Windows

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[camera_2d.cpp, строка 458](../source/scene/50009c888f4511.html#f8)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[camera_2d.cpp, строка 468](../source/scene/50009c888f4511.html#f9)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-52259f2a76a472"></a>

### `set_anchor_mode(anchor_mode: enum::Camera2D.AnchorMode) → void`

[camera_2d.cpp, строка 472](../source/scene/50009c888f4511.html#f10)

Записывает значение свойства `anchor_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c67ffa7743de3"></a>

### `get_anchor_mode() → enum::Camera2D.AnchorMode`

[camera_2d.cpp, строка 480](../source/scene/50009c888f4511.html#f11)

Возвращает значение свойства `anchor_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b82d7a84f9975"></a>

### `set_ignore_rotation(ignore: bool) → void`

[camera_2d.cpp, строка 484](../source/scene/50009c888f4511.html#f12)

Записывает значение свойства `ignore_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ff11fa4837ae4"></a>

### `is_ignoring_rotation() → bool`

[camera_2d.cpp, строка 500](../source/scene/50009c888f4511.html#f13)

Возвращает значение свойства `ignore_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-58cb3e16a306c1"></a>

### `set_process_callback(mode: enum::Camera2D.Camera2DProcessCallback) → void`

[camera_2d.cpp, строка 516](../source/scene/50009c888f4511.html#f16)

Записывает значение свойства `process_callback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d247f77c6ca942"></a>

### `get_process_callback() → enum::Camera2D.Camera2DProcessCallback`

[camera_2d.cpp, строка 546](../source/scene/50009c888f4511.html#f19)

Возвращает значение свойства `process_callback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[camera_2d.cpp, строка 525](../source/scene/50009c888f4511.html#f17)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[camera_2d.cpp, строка 542](../source/scene/50009c888f4511.html#f18)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb56798aa7a7a4"></a>

### `set_limit_enabled(limit_enabled: bool) → void`

[camera_2d.cpp, строка 504](../source/scene/50009c888f4511.html#f14)

Записывает значение свойства `limit_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9efb372b1aba01"></a>

### `is_limit_enabled() → bool`

[camera_2d.cpp, строка 512](../source/scene/50009c888f4511.html#f15)

Возвращает значение свойства `limit_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efbe575016e039"></a>

### `set_limit_smoothing_enabled(limit_smoothing_enabled: bool) → void`

[camera_2d.cpp, строка 639](../source/scene/50009c888f4511.html#f28)

Записывает значение свойства `limit_smoothed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9d12e4958ac90c"></a>

### `is_limit_smoothing_enabled() → bool`

[camera_2d.cpp, строка 647](../source/scene/50009c888f4511.html#f29)

Возвращает значение свойства `limit_smoothed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2a7504452a90cc"></a>

### `set_drag_vertical_enabled(enabled: bool) → void`

[camera_2d.cpp, строка 761](../source/scene/50009c888f4511.html#f47)

Записывает значение свойства `drag_vertical_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-554c3d64259a08"></a>

### `is_drag_vertical_enabled() → bool`

[camera_2d.cpp, строка 765](../source/scene/50009c888f4511.html#f48)

Возвращает значение свойства `drag_vertical_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e86d441329110a"></a>

### `set_drag_horizontal_enabled(enabled: bool) → void`

[camera_2d.cpp, строка 753](../source/scene/50009c888f4511.html#f45)

Записывает значение свойства `drag_horizontal_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc163810c4b822"></a>

### `is_drag_horizontal_enabled() → bool`

[camera_2d.cpp, строка 757](../source/scene/50009c888f4511.html#f46)

Возвращает значение свойства `drag_horizontal_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-87d8b9f2c8043d"></a>

### `set_drag_vertical_offset(offset: float) → void`

[camera_2d.cpp, строка 769](../source/scene/50009c888f4511.html#f49)

Записывает значение свойства `drag_vertical_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6feb8073ff40c"></a>

### `get_drag_vertical_offset() → float`

[camera_2d.cpp, строка 780](../source/scene/50009c888f4511.html#f50)

Возвращает значение свойства `drag_vertical_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89b0920f0588d7"></a>

### `set_drag_horizontal_offset(offset: float) → void`

[camera_2d.cpp, строка 784](../source/scene/50009c888f4511.html#f51)

Записывает значение свойства `drag_horizontal_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b71d366c2c65e"></a>

### `get_drag_horizontal_offset() → float`

[camera_2d.cpp, строка 795](../source/scene/50009c888f4511.html#f52)

Возвращает значение свойства `drag_horizontal_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7bc54f1daa4bf7"></a>

### `set_zoom(zoom: Vector2) → void`

[camera_2d.cpp, строка 105](../source/scene/50009c888f4511.html#f3)

Записывает значение свойства `zoom`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f470be86a0fdbb"></a>

### `get_zoom() → Vector2`

[camera_2d.cpp, строка 116](../source/scene/50009c888f4511.html#f4)

Возвращает значение свойства `zoom`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a14c46611d050"></a>

### `set_custom_viewport(viewport: Node) → void`

[camera_2d.cpp, строка 810](../source/scene/50009c888f4511.html#f55)

Записывает значение свойства `custom_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b8ffeaabd00d4e"></a>

### `get_custom_viewport() → Node`

[camera_2d.cpp, строка 844](../source/scene/50009c888f4511.html#f56)

Возвращает значение свойства `custom_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-be256f10107733"></a>

### `set_position_smoothing_speed(position_smoothing_speed: float) → void`

[camera_2d.cpp, строка 702](../source/scene/50009c888f4511.html#f36)

Записывает значение свойства `position_smoothing_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1c40b5f6934af8"></a>

### `get_position_smoothing_speed() → float`

[camera_2d.cpp, строка 710](../source/scene/50009c888f4511.html#f37)

Возвращает значение свойства `position_smoothing_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c74ecdf7fb1fea"></a>

### `set_position_smoothing_enabled(enabled: bool) → void`

[camera_2d.cpp, строка 799](../source/scene/50009c888f4511.html#f53)

Записывает значение свойства `position_smoothing_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ba0d4d4654d8b2"></a>

### `is_position_smoothing_enabled() → bool`

[camera_2d.cpp, строка 806](../source/scene/50009c888f4511.html#f54)

Возвращает значение свойства `position_smoothing_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78e26f3b15eb56"></a>

### `set_rotation_smoothing_enabled(enabled: bool) → void`

[camera_2d.cpp, строка 726](../source/scene/50009c888f4511.html#f40)

Записывает значение свойства `rotation_smoothing_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a4df9fd21477e5"></a>

### `is_rotation_smoothing_enabled() → bool`

[camera_2d.cpp, строка 733](../source/scene/50009c888f4511.html#f41)

Возвращает значение свойства `rotation_smoothing_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-197698c7ca2648"></a>

### `set_rotation_smoothing_speed(speed: float) → void`

[camera_2d.cpp, строка 714](../source/scene/50009c888f4511.html#f38)

Записывает значение свойства `rotation_smoothing_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-951ebfa6ae07af"></a>

### `get_rotation_smoothing_speed() → float`

[camera_2d.cpp, строка 722](../source/scene/50009c888f4511.html#f39)

Возвращает значение свойства `rotation_smoothing_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8798e9c9291b9f"></a>

### `set_screen_drawing_enabled(screen_drawing_enabled: bool) → void`

[camera_2d.cpp, строка 848](../source/scene/50009c888f4511.html#f57)

Записывает значение свойства `editor_draw_screen`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a2bb30847c9a94"></a>

### `is_screen_drawing_enabled() → bool`

[camera_2d.cpp, строка 855](../source/scene/50009c888f4511.html#f58)

Возвращает значение свойства `editor_draw_screen`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e49ee6779b16ab"></a>

### `set_limit_drawing_enabled(limit_drawing_enabled: bool) → void`

[camera_2d.cpp, строка 859](../source/scene/50009c888f4511.html#f59)

Записывает значение свойства `editor_draw_limits`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0bfbdf16e27a5b"></a>

### `is_limit_drawing_enabled() → bool`

[camera_2d.cpp, строка 866](../source/scene/50009c888f4511.html#f60)

Возвращает значение свойства `editor_draw_limits`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-860157c78d6b6e"></a>

### `set_margin_drawing_enabled(margin_drawing_enabled: bool) → void`

[camera_2d.cpp, строка 870](../source/scene/50009c888f4511.html#f61)

Записывает значение свойства `editor_draw_drag_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-19cb3a567ebc53"></a>

### `is_margin_drawing_enabled() → bool`

[camera_2d.cpp, строка 877](../source/scene/50009c888f4511.html#f62)

Возвращает значение свойства `editor_draw_drag_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/camera_2d.cpp](../source/scene/50009c888f4511.html)
- [scene/2d/camera_2d.h](../source/scene/6f8a8ff4174443.html)
