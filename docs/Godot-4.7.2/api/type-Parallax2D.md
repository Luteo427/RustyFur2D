# Parallax2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Parallax2D.xml)

Узел, используемый для создания параллаксного прокручиваемого фона.

[Parallax2D](type-Parallax2D.md) используется для создания эффекта параллакса. Он может двигаться с разной скоростью относительно движения камеры с помощью `scroll_scale`. Это создает иллюзию глубины в 2D-игре. Если требуется ручная прокрутка, положение [Camera2D](type-Camera2D.md) можно игнорировать с помощью `ignore_camera_scroll`.
**Примечание:** Любые изменения положения этого узла, внесенные после того, как он вошел в дерево сцены, будут переопределены, если `ignore_camera_scroll` равно `false` или `screen_offset` изменено.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Parallax](../manual/tutorials/2d/2d_parallax.html)

## Свойства

<a id="entry-7ae6cd411ba795"></a>

### `autoscroll`

Тип `Vector2` · Запись `set_autoscroll` · Чтение `get_autoscroll` · По умолчанию `Vector2(0, 0)`

Скорость, с которой смещение прокручивается автоматически, в пикселях в секунду.

<a id="entry-56e89e05a294ec"></a>

### `follow_viewport`

Тип `bool` · Запись `set_follow_viewport` · Чтение `get_follow_viewport` · По умолчанию `true`

Если `true`, этот [Parallax2D](type-Parallax2D.md) смещен на текущую позицию камеры. Если [Parallax2D](type-Parallax2D.md) находится в [CanvasLayer](type-CanvasLayer.md) отдельно от текущей камеры, может быть желательно сопоставить значение с `CanvasLayer.follow_viewport_enabled`.

<a id="entry-5136b946cd5453"></a>

### `ignore_camera_scroll`

Тип `bool` · Запись `set_ignore_camera_scroll` · Чтение `is_ignore_camera_scroll` · По умолчанию `false`

Если `true`, положение [Parallax2D](type-Parallax2D.md) не зависит от положения камеры.

<a id="entry-46763dfc35b8e3"></a>

### `limit_begin`

Тип `Vector2` · Запись `set_limit_begin` · Чтение `get_limit_begin` · По умолчанию `Vector2(-10000000, -10000000)`

Верхний левый предел для начала прокрутки. Если камера выходит за пределы этого предела, [Parallax2D](type-Parallax2D.md) останавливает прокрутку. Должно быть меньше, чем `limit_end` минус размер области просмотра, чтобы работать.

<a id="entry-ec0689169802e8"></a>

### `limit_end`

Тип `Vector2` · Запись `set_limit_end` · Чтение `get_limit_end` · По умолчанию `Vector2(10000000, 10000000)`

Нижний правый предел для прокрутки до конца. Если камера находится за пределами этого предела, [Parallax2D](type-Parallax2D.md) остановит прокрутку. Должно быть больше, чем `limit_begin` и размер области просмотра, объединенные для работы.

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `2`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для Parallax2D.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

<a id="entry-b3614fdb4a4316"></a>

### `repeat_size`

Тип `Vector2` · Запись `set_repeat_size` · Чтение `get_repeat_size` · По умолчанию `Vector2(0, 0)`

Повторяет [Texture2D](type-Texture2D.md) каждого из дочерних узлов этого узла и смещает их на это значение. При прокрутке положение узла зацикливается, создавая иллюзию бесконечного прокручивающегося фона, если значения больше размера экрана. Если ось установлена на `0`, [Texture2D](type-Texture2D.md) не будет повторяться.

<a id="entry-5990eea411d920"></a>

### `repeat_times`

Тип `int` · Запись `set_repeat_times` · Чтение `get_repeat_times` · По умолчанию `1`

Переопределяет количество повторений текстуры. Каждая копия текстуры равномерно распространяется от оригинала на `repeat_size`. Полезно при уменьшении масштаба с помощью камеры.

<a id="entry-fa03d48fd33c75"></a>

### `screen_offset`

Тип `Vector2` · Запись `set_screen_offset` · Чтение `get_screen_offset` · По умолчанию `Vector2(0, 0)`

Смещение, используемое для прокрутки этого [Parallax2D](type-Parallax2D.md). Это значение обновляется автоматически, если только `ignore_camera_scroll` не равен `true`.

<a id="entry-bb46ca0b385223"></a>

### `scroll_offset`

Тип `Vector2` · Запись `set_scroll_offset` · Чтение `get_scroll_offset` · По умолчанию `Vector2(0, 0)`

Смещение [Parallax2D](type-Parallax2D.md). Аналогично `screen_offset` и `Node2D.position`, но не будет переопределено.
**Примечание:** Значения будут цикличными, если `repeat_size` будет установлен выше, чем `0`.

<a id="entry-d22dbce76af62d"></a>

### `scroll_scale`

Тип `Vector2` · Запись `set_scroll_scale` · Чтение `get_scroll_scale` · По умолчанию `Vector2(1, 1)`

Множитель для конечного смещения [Parallax2D](type-Parallax2D.md). Может использоваться для имитации расстояния от камеры.
Например, значение `1` прокручивает с той же скоростью, что и камера. Значение больше `1` прокручивает быстрее, делая объекты ближе. Меньше `1` прокручивает медленнее, делая объекты дальше, а значение `0` полностью останавливает объекты.

## Дополнительные методы в дампе Windows

<a id="entry-c141d733e957e6"></a>

### `set_scroll_scale(scale: Vector2) → void`

[parallax_2d.cpp, строка 155](../source/scene/dc940ebd0af069.html#f7)

Записывает значение свойства `scroll_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5d6931d961e21d"></a>

### `get_scroll_scale() → Vector2`

[parallax_2d.cpp, строка 159](../source/scene/dc940ebd0af069.html#f8)

Возвращает значение свойства `scroll_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dccf4640f7df67"></a>

### `set_repeat_size(repeat_size: Vector2) → void`

[parallax_2d.cpp, строка 163](../source/scene/dc940ebd0af069.html#f9)

Записывает значение свойства `repeat_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a40fc5ef7fbf97"></a>

### `get_repeat_size() → Vector2`

[parallax_2d.cpp, строка 175](../source/scene/dc940ebd0af069.html#f10)

Возвращает значение свойства `repeat_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12828be6ed750d"></a>

### `set_repeat_times(repeat_times: int) → void`

[parallax_2d.cpp, строка 179](../source/scene/dc940ebd0af069.html#f11)

Записывает значение свойства `repeat_times`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ab8a046859931"></a>

### `get_repeat_times() → int`

[parallax_2d.cpp, строка 189](../source/scene/dc940ebd0af069.html#f12)

Возвращает значение свойства `repeat_times`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c9d75d7db865b"></a>

### `set_autoscroll(autoscroll: Vector2) → void`

[parallax_2d.cpp, строка 207](../source/scene/dc940ebd0af069.html#f15)

Записывает значение свойства `autoscroll`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a28003d27e0375"></a>

### `get_autoscroll() → Vector2`

[parallax_2d.cpp, строка 218](../source/scene/dc940ebd0af069.html#f16)

Возвращает значение свойства `autoscroll`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d3da18e158c36"></a>

### `set_scroll_offset(offset: Vector2) → void`

[parallax_2d.cpp, строка 193](../source/scene/dc940ebd0af069.html#f13)

Записывает значение свойства `scroll_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-44e3e4043688ee"></a>

### `get_scroll_offset() → Vector2`

[parallax_2d.cpp, строка 203](../source/scene/dc940ebd0af069.html#f14)

Возвращает значение свойства `scroll_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0e8a45dab410ad"></a>

### `set_screen_offset(offset: Vector2) → void`

[parallax_2d.cpp, строка 222](../source/scene/dc940ebd0af069.html#f17)

Записывает значение свойства `screen_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62d725f7c6bda0"></a>

### `get_screen_offset() → Vector2`

[parallax_2d.cpp, строка 232](../source/scene/dc940ebd0af069.html#f18)

Возвращает значение свойства `screen_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e77c3fa00b000"></a>

### `set_limit_begin(offset: Vector2) → void`

[parallax_2d.cpp, строка 236](../source/scene/dc940ebd0af069.html#f19)

Записывает значение свойства `limit_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7f974ba1927cd4"></a>

### `get_limit_begin() → Vector2`

[parallax_2d.cpp, строка 240](../source/scene/dc940ebd0af069.html#f20)

Возвращает значение свойства `limit_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-03f453b3ef3765"></a>

### `set_limit_end(offset: Vector2) → void`

[parallax_2d.cpp, строка 244](../source/scene/dc940ebd0af069.html#f21)

Записывает значение свойства `limit_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-179a3dd265d8e9"></a>

### `get_limit_end() → Vector2`

[parallax_2d.cpp, строка 248](../source/scene/dc940ebd0af069.html#f22)

Возвращает значение свойства `limit_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89e1d5d2443d16"></a>

### `set_follow_viewport(follow: bool) → void`

[parallax_2d.cpp, строка 252](../source/scene/dc940ebd0af069.html#f23)

Записывает значение свойства `follow_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e833e01938b4e2"></a>

### `get_follow_viewport() → bool`

[parallax_2d.cpp, строка 256](../source/scene/dc940ebd0af069.html#f24)

Возвращает значение свойства `follow_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59316dadf26adc"></a>

### `set_ignore_camera_scroll(ignore: bool) → void`

[parallax_2d.cpp, строка 260](../source/scene/dc940ebd0af069.html#f25)

Записывает значение свойства `ignore_camera_scroll`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-499a3d6240489d"></a>

### `is_ignore_camera_scroll() → bool`

[parallax_2d.cpp, строка 264](../source/scene/dc940ebd0af069.html#f26)

Возвращает значение свойства `ignore_camera_scroll`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/2d/parallax_2d.cpp](../source/scene/dc940ebd0af069.html)
