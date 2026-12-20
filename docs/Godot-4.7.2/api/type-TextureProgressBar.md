# TextureProgressBar

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextureProgressBar.xml)

Текстурная полоса прогресса. Полезно для экранов загрузки и полосок жизни или выносливости.

TextureProgressBar работает как [ProgressBar](type-ProgressBar.md), но использует до 3 текстур вместо ресурса Godot [Theme](type-Theme.md). Его можно использовать для создания горизонтальных, вертикальных и радиальных индикаторов прогресса.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-987547ab45463d"></a>

### `get_stretch_margin(margin: int) → int`

[texture_progress_bar.cpp, строка 67](../source/scene/ddabfbc9e232e6.html#f5)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает растягиваемое поле с указанным индексом. См. `stretch_margin_bottom` и связанные свойства.

<a id="entry-b1cf0b9d1ed3af"></a>

### `set_stretch_margin(margin: int, value: int) → void`

[texture_progress_bar.cpp, строка 55](../source/scene/ddabfbc9e232e6.html#f4)

Аргумент `margin` · Перечисление `Side`

Устанавливает растягиваемое поле с указанным индексом. См. `stretch_margin_bottom` и связанные свойства.

## Свойства

<a id="entry-df45335b4892a2"></a>

### `fill_mode`

Тип `int` · Запись `set_fill_mode` · Чтение `get_fill_mode` · По умолчанию `0`

Направление заполнения. См. `FillMode` для возможных значений.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для TextureProgressBar.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-90ef6e6853325e"></a>

### `nine_patch_stretch`

Тип `bool` · Запись `set_nine_patch_stretch` · Чтение `get_nine_patch_stretch` · По умолчанию `false`

Если `true`, Godot обрабатывает текстуры полосы как в [NinePatchRect](type-NinePatchRect.md). Используйте свойства `stretch_margin_*`, такие как `stretch_margin_bottom`, чтобы настроить сетку 3×3 девяти частей. При использовании радиального `fill_mode` эта настройка включит растяжение только для `texture_progress`, тогда как `texture_under` и `texture_over` будут обрабатываться как в [NinePatchRect](type-NinePatchRect.md).

<a id="entry-362efbf3a3cf9b"></a>

### `radial_center_offset`

Тип `Vector2` · Запись `set_radial_center_offset` · Чтение `get_radial_center_offset` · По умолчанию `Vector2(0, 0)`

Смещает `texture_progress`, если `fill_mode` — `FILL_CLOCKWISE`, `FILL_COUNTER_CLOCKWISE` или `FILL_CLOCKWISE_AND_COUNTER_CLOCKWISE`.
**Примечание:** Эффективный радиальный центр всегда остается в пределах `texture_progress`. Если вам нужно переместить его за пределы границ текстуры, измените `texture_progress`, чтобы он содержал дополнительное пустое пространство там, где это необходимо.

<a id="entry-9bc1d5af922ffc"></a>

### `radial_fill_degrees`

Тип `float` · Запись `set_fill_degrees` · Чтение `get_fill_degrees` · По умолчанию `360.0`

Верхний предел для заполнения `texture_progress`, если `fill_mode` — `FILL_CLOCKWISE`, `FILL_COUNTER_CLOCKWISE` или `FILL_CLOCKWISE_AND_COUNTER_CLOCKWISE`. Когда `value` узла равно его `max_value`, текстура заполняется до этого угла.
См. `Range.value`, `Range.max_value`.

<a id="entry-b919b62d824d67"></a>

### `radial_initial_angle`

Тип `float` · Запись `set_radial_initial_angle` · Чтение `get_radial_initial_angle` · По умолчанию `0.0`

Начальный угол для заполнения `texture_progress`, если `fill_mode` равен `FILL_CLOCKWISE`, `FILL_COUNTER_CLOCKWISE` или `FILL_CLOCKWISE_AND_COUNTER_CLOCKWISE`. Когда `value` узла равно его `min_value`, текстура вообще не отображается. Когда `value` увеличивается, текстура заполняется и стремится к `radial_fill_degrees`.
**Примечание:** `radial_initial_angle` заключен между `0` и `360` градусами (включительно).

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для TextureProgressBar.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Запись `set_step` · Чтение `get_step` · Переопределяет `Range` · По умолчанию `1.0`

Свойство унаследовано от [Range](type-Range.md). Здесь приведено значение для TextureProgressBar.

Если значение параметра `value` больше `0.0`, оно всегда будет округляться до кратного значения этого свойства, превышающего `min_value`. Например, если `min_value` равно `0.1`, а step равно `0.2`, то значение параметра `value` будет ограничено значениями `0.1`, `0.3`, `0.5` и так далее. Если `rounded` также равно `true`, значение параметра `value` сначала будет округляться до кратного значения этого свойства, а затем до ближайшего целого числа.

<a id="entry-7b6477e4f565b7"></a>

### `stretch_margin_bottom`

Тип `int` · Запись `set_stretch_margin` · Чтение `get_stretch_margin` · По умолчанию `0`

Высота нижнего ряда 9-частей. Поле 16 означает, что нижние углы и сторона 9-slice будут иметь высоту 16 пикселей. Вы можете задать все 4 значения полей по отдельности, чтобы создать панели с неравномерными границами. Действует только если `nine_patch_stretch` равен `true`.

<a id="entry-598e82d01f5368"></a>

### `stretch_margin_left`

Тип `int` · Запись `set_stretch_margin` · Чтение `get_stretch_margin` · По умолчанию `0`

Ширина левого столбца 9-patch. Действует только если `nine_patch_stretch` равен `true`.

<a id="entry-fd4c19a5b8eb64"></a>

### `stretch_margin_right`

Тип `int` · Запись `set_stretch_margin` · Чтение `get_stretch_margin` · По умолчанию `0`

Ширина правого столбца 9-patch. Действует только если `nine_patch_stretch` равен `true`.

<a id="entry-8f47fbe816c672"></a>

### `stretch_margin_top`

Тип `int` · Запись `set_stretch_margin` · Чтение `get_stretch_margin` · По умолчанию `0`

Высота верхнего ряда 9-patch. Действует только если `nine_patch_stretch` равен `true`.

<a id="entry-d397eedee2a057"></a>

### `texture_over`

Тип `Texture2D` · Запись `set_over_texture` · Чтение `get_over_texture`

[Texture2D](type-Texture2D.md), которая рисует поверх полосы прогресса. Используйте ее для добавления бликов или верхней рамки, которая скрывает часть `texture_progress`.

<a id="entry-e827b21ad27d11"></a>

### `texture_progress`

Тип `Texture2D` · Запись `set_progress_texture` · Чтение `get_progress_texture`

[Texture2D](type-Texture2D.md), которая обрезает на основе `value` и `fill_mode` узла. По мере увеличения `value` текстура заполняется. Она отображается полностью, когда `value` достигает `max_value`. Она не отображается вообще, если `value` равно `min_value`.
Свойство `value` происходит от [Range](type-Range.md). См. `Range.value`, `Range.min_value`, `Range.max_value`.

<a id="entry-f797b2fed5e512"></a>

### `texture_progress_offset`

Тип `Vector2` · Запись `set_texture_progress_offset` · Чтение `get_texture_progress_offset` · По умолчанию `Vector2(0, 0)`

Смещение `texture_progress`. Полезно для `texture_over` и `texture_under` с причудливыми границами, чтобы избежать прозрачных полей в вашей текстуре прогресса.

<a id="entry-bf0af3e702116f"></a>

### `texture_under`

Тип `Texture2D` · Запись `set_under_texture` · Чтение `get_under_texture`

[Texture2D](type-Texture2D.md) рисуется под полосой прогресса. Фон полосы.

<a id="entry-6f4ef4910e6409"></a>

### `tint_over`

Тип `Color` · Запись `set_tint_over` · Чтение `get_tint_over` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Умножает цвет текстуры `texture_over` панели. Эффект похож на `CanvasItem.modulate`, за исключением того, что он влияет только на эту конкретную текстуру, а не на весь узел.

<a id="entry-8b85698d8678b9"></a>

### `tint_progress`

Тип `Color` · Запись `set_tint_progress` · Чтение `get_tint_progress` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Умножает цвет текстуры `texture_progress` полосы.

<a id="entry-be9906c87459cb"></a>

### `tint_under`

Тип `Color` · Запись `set_tint_under` · Чтение `get_tint_under` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Умножает цвет текстуры `texture_under` панели.

## Константы и перечисления

<a id="entry-d1b534dbe5f026"></a>

### `FILL_LEFT_TO_RIGHT`

Значение `0` · Перечисление `FillMode`

`texture_progress` заполняется слева направо.

<a id="entry-c282a3620d97e5"></a>

### `FILL_RIGHT_TO_LEFT`

Значение `1` · Перечисление `FillMode`

`texture_progress` заполняется справа налево.

<a id="entry-ef8bf30add255b"></a>

### `FILL_TOP_TO_BOTTOM`

Значение `2` · Перечисление `FillMode`

`texture_progress` заполняется сверху вниз.

<a id="entry-ae56dcd0ec1ab2"></a>

### `FILL_BOTTOM_TO_TOP`

Значение `3` · Перечисление `FillMode`

`texture_progress` заполняется снизу вверх.

<a id="entry-5b916e586548ee"></a>

### `FILL_CLOCKWISE`

Значение `4` · Перечисление `FillMode`

Превращает узел в радиальный столбец. `texture_progress` заполняется по часовой стрелке. См. `radia_center_offset`, `radia_initial_angle` и `radia_fill_degrees` для управления способом заполнения столбца.

<a id="entry-31ad690d7b12a1"></a>

### `FILL_COUNTER_CLOCKWISE`

Значение `5` · Перечисление `FillMode`

Превращает узел в радиальный столбец. `texture_progress` заполняется против часовой стрелки. См. `radia_center_offset`, `radia_initial_angle` и `radia_fill_degrees` для управления способом заполнения столбца.

<a id="entry-3c60882a905cf4"></a>

### `FILL_BILINEAR_LEFT_AND_RIGHT`

Значение `6` · Перечисление `FillMode`

`texture_progress` заполняется от центра, расширяясь как влево, так и вправо.

<a id="entry-f33a53599a83ea"></a>

### `FILL_BILINEAR_TOP_AND_BOTTOM`

Значение `7` · Перечисление `FillMode`

`texture_progress` заполняется от центра, расширяясь как вверх, так и вниз.

<a id="entry-26c2b3974396b3"></a>

### `FILL_CLOCKWISE_AND_COUNTER_CLOCKWISE`

Значение `8` · Перечисление `FillMode`

Превращает узел в радиальный столбец. `texture_progress` заполняется радиально от центра, расширяясь как по часовой стрелке, так и против часовой стрелки. См. `radia_center_offset`, `radia_initial_angle` и `radia_fill_degrees` для управления способом заполнения столбца.

## Дополнительные методы в дампе Windows

<a id="entry-898e2c74dfe229"></a>

### `set_under_texture(tex: Texture2D) → void`

[texture_progress_bar.cpp, строка 39](../source/scene/ddabfbc9e232e6.html#f0)

Записывает значение свойства `texture_under`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32c56b12d88f32"></a>

### `get_under_texture() → Texture2D`

[texture_progress_bar.cpp, строка 43](../source/scene/ddabfbc9e232e6.html#f1)

Возвращает значение свойства `texture_under`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a74df485bd8b81"></a>

### `set_progress_texture(tex: Texture2D) → void`

[texture_progress_bar.cpp, строка 105](../source/scene/ddabfbc9e232e6.html#f9)

Записывает значение свойства `texture_progress`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-816b5f125123b1"></a>

### `get_progress_texture() → Texture2D`

[texture_progress_bar.cpp, строка 109](../source/scene/ddabfbc9e232e6.html#f10)

Возвращает значение свойства `texture_progress`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-45868c6172d37d"></a>

### `set_over_texture(tex: Texture2D) → void`

[texture_progress_bar.cpp, строка 47](../source/scene/ddabfbc9e232e6.html#f2)

Записывает значение свойства `texture_over`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-317b89883b1ade"></a>

### `get_over_texture() → Texture2D`

[texture_progress_bar.cpp, строка 51](../source/scene/ddabfbc9e232e6.html#f3)

Возвращает значение свойства `texture_over`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bd2896ff4185bc"></a>

### `set_fill_mode(mode: int) → void`

[texture_progress_bar.cpp, строка 581](../source/scene/ddabfbc9e232e6.html#f25)

Записывает значение свойства `fill_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97ff0b4847b452"></a>

### `get_fill_mode() → int`

[texture_progress_bar.cpp, строка 593](../source/scene/ddabfbc9e232e6.html#f26)

Возвращает значение свойства `fill_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3c00e4dfa206e"></a>

### `set_tint_under(tint: Color) → void`

[texture_progress_bar.cpp, строка 126](../source/scene/ddabfbc9e232e6.html#f13)

Записывает значение свойства `tint_under`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d758606f8bf5c3"></a>

### `get_tint_under() → Color`

[texture_progress_bar.cpp, строка 135](../source/scene/ddabfbc9e232e6.html#f14)

Возвращает значение свойства `tint_under`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f5491852d10fd9"></a>

### `set_tint_progress(tint: Color) → void`

[texture_progress_bar.cpp, строка 139](../source/scene/ddabfbc9e232e6.html#f15)

Записывает значение свойства `tint_progress`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d64495d63e0b4"></a>

### `get_tint_progress() → Color`

[texture_progress_bar.cpp, строка 148](../source/scene/ddabfbc9e232e6.html#f16)

Возвращает значение свойства `tint_progress`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-381e711e482e94"></a>

### `set_tint_over(tint: Color) → void`

[texture_progress_bar.cpp, строка 152](../source/scene/ddabfbc9e232e6.html#f17)

Записывает значение свойства `tint_over`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49a79601c11389"></a>

### `get_tint_over() → Color`

[texture_progress_bar.cpp, строка 161](../source/scene/ddabfbc9e232e6.html#f18)

Возвращает значение свойства `tint_over`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d8e8317fa36f13"></a>

### `set_texture_progress_offset(offset: Vector2) → void`

Записывает значение свойства `texture_progress_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f2fa31220eaa6"></a>

### `get_texture_progress_offset() → Vector2`

Возвращает значение свойства `texture_progress_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f5de352f1b3c68"></a>

### `set_radial_initial_angle(mode: float) → void`

[texture_progress_bar.cpp, строка 597](../source/scene/ddabfbc9e232e6.html#f27)

Записывает значение свойства `radial_initial_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-598f13798e3454"></a>

### `get_radial_initial_angle() → float`

[texture_progress_bar.cpp, строка 612](../source/scene/ddabfbc9e232e6.html#f28)

Возвращает значение свойства `radial_initial_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b57cb7f810a4e2"></a>

### `set_radial_center_offset(mode: Vector2) → void`

[texture_progress_bar.cpp, строка 631](../source/scene/ddabfbc9e232e6.html#f31)

Записывает значение свойства `radial_center_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ab2c1d7eb551c0"></a>

### `get_radial_center_offset() → Vector2`

[texture_progress_bar.cpp, строка 640](../source/scene/ddabfbc9e232e6.html#f32)

Возвращает значение свойства `radial_center_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-77ffa2f45e7c30"></a>

### `set_fill_degrees(mode: float) → void`

[texture_progress_bar.cpp, строка 616](../source/scene/ddabfbc9e232e6.html#f29)

Записывает значение свойства `radial_fill_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eaedc50d705133"></a>

### `get_fill_degrees() → float`

[texture_progress_bar.cpp, строка 627](../source/scene/ddabfbc9e232e6.html#f30)

Возвращает значение свойства `radial_fill_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83782167b872c2"></a>

### `set_nine_patch_stretch(stretch: bool) → void`

[texture_progress_bar.cpp, строка 72](../source/scene/ddabfbc9e232e6.html#f6)

Записывает значение свойства `nine_patch_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f019989eb43186"></a>

### `get_nine_patch_stretch() → bool`

[texture_progress_bar.cpp, строка 83](../source/scene/ddabfbc9e232e6.html#f7)

Возвращает значение свойства `nine_patch_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/texture_progress_bar.cpp](../source/scene/ddabfbc9e232e6.html)
