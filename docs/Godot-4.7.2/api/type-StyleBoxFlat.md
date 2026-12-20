# StyleBoxFlat

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StyleBox](type-StyleBox.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StyleBoxFlat.xml)

Настраиваемый [StyleBox](type-StyleBox.md), не использующий текстуру.

Настраивая различные свойства этого stylebox'а, вы можете добиться многих общих видов без необходимости использования текстуры. Это включает в себя опциональные скругленные границы, сглаживание, тени и наклон.
Установка радиуса угла на высокие значения допускается. Как только углы перекрываются, stylebox переключается на относительную систему:


```
height = 30
corner_radius_top_left = 50
corner_radius_bottom_left = 100
```


Относительная система теперь будет использовать соотношение 1:2 двух левых углов для расчета фактической ширины угла. Оба сложенных угла **никогда** не будут больше высоты. Результат:


```
corner_radius_top_left: 10
corner_radius_bottom_left: 20
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-377d578fa68426"></a>

### `get_border_width(margin: int) → int`

[style_box_flat.cpp, строка 90](../source/scene/fedc53084aa32f.html#f9)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает указанную ширину границы `Side`.

<a id="entry-0243084103c4e4"></a>

### `get_border_width_min() → int`

[style_box_flat.cpp, строка 80](../source/scene/fedc53084aa32f.html#f7)

Модификаторы `const`

Возвращает наименьшую ширину границы из всех четырех границ.

<a id="entry-2e014c4c5882ee"></a>

### `get_corner_radius(corner: int) → int`

[style_box_flat.cpp, строка 127](../source/scene/fedc53084aa32f.html#f15)

Модификаторы `const`

Аргумент `corner` · Перечисление `Corner`

Возвращает радиус заданного `corner`.

<a id="entry-29d37058c4e454"></a>

### `get_expand_margin(margin: int) → float`

[style_box_flat.cpp, строка 162](../source/scene/fedc53084aa32f.html#f21)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает размер указанного поля расширения `Side`.

<a id="entry-25948739124c17"></a>

### `set_border_width(margin: int, width: int) → void`

[style_box_flat.cpp, строка 84](../source/scene/fedc53084aa32f.html#f8)

Аргумент `margin` · Перечисление `Side`

Устанавливает ширину границы указанного элемента `Side` на `width` пикселей.

<a id="entry-56f7df5dff13e8"></a>

### `set_border_width_all(width: int) → void`

[style_box_flat.cpp, строка 72](../source/scene/fedc53084aa32f.html#f6)

Устанавливает ширину границы на `width` пикселей для всех сторон.

<a id="entry-1289a544e6fe33"></a>

### `set_corner_radius(corner: int, radius: int) → void`

[style_box_flat.cpp, строка 104](../source/scene/fedc53084aa32f.html#f12)

Аргумент `corner` · Перечисление `Corner`

Устанавливает радиус угла равным `radius` пикселей для заданного `corner`.

<a id="entry-18e087e2fcc993"></a>

### `set_corner_radius_all(radius: int) → void`

[style_box_flat.cpp, строка 110](../source/scene/fedc53084aa32f.html#f13)

Устанавливает радиус угла равным `radius` пикселей для всех углов.

<a id="entry-0b65a736e9bc00"></a>

### `set_expand_margin(margin: int, size: float) → void`

[style_box_flat.cpp, строка 141](../source/scene/fedc53084aa32f.html#f18)

Аргумент `margin` · Перечисление `Side`

Устанавливает поле расширения на `size` пикселей для указанной `Side`.

<a id="entry-559a24e472f933"></a>

### `set_expand_margin_all(size: float) → void`

[style_box_flat.cpp, строка 147](../source/scene/fedc53084aa32f.html#f19)

Устанавливает поле расширения на `size` пикселей для всех сторон.

## Свойства

<a id="entry-64560ced0b4ab0"></a>

### `anti_aliasing`

Тип `bool` · Запись `set_anti_aliased` · Чтение `is_anti_aliased` · По умолчанию `true`

Сглаживание рисует небольшое кольцо вокруг краев, которое постепенно переходит в прозрачность. В результате края выглядят намного более гладкими. Это заметно только при использовании скругленных углов или `skew`.
**Примечание:** При использовании скошенных углов с углами в 45 градусов (`corner_detail` = 1) рекомендуется установить `anti_aliasing` на `false`, чтобы обеспечить четкость изображения и избежать возможных визуальных сбоев.

<a id="entry-914d64b1d158bd"></a>

### `anti_aliasing_size`

Тип `float` · Запись `set_aa_size` · Чтение `get_aa_size` · По умолчанию `1.0`

Это изменяет размер эффекта сглаживания. `1.0` рекомендуется для оптимального результата в масштабе 100%, аналогично тому, как скругленные прямоугольники отображаются в веб-браузерах и большинстве программ для векторной графики.
**Примечание:** Более высокие значения могут привести к эффекту размытия, но также могут создать нежелательные артефакты на небольших полях с углами большого радиуса.

<a id="entry-8c28e2d176d590"></a>

### `bg_color`

Тип `Color` · Запись `set_bg_color` · Чтение `get_bg_color` · По умолчанию `Color(0.6, 0.6, 0.6, 1)`

Цвет фона stylebox.

<a id="entry-8d788fa53a77ef"></a>

### `border_blend`

Тип `bool` · Запись `set_border_blend` · Чтение `get_border_blend` · По умолчанию `false`

Если `true`, граница будет сливаться с цветом фона.

<a id="entry-fbad32badfae63"></a>

### `border_color`

Тип `Color` · Запись `set_border_color` · Чтение `get_border_color` · По умолчанию `Color(0.8, 0.8, 0.8, 1)`

Устанавливает цвет границы.

<a id="entry-0fd5baa1186ce8"></a>

### `border_width_bottom`

Тип `int` · Запись `set_border_width` · Чтение `get_border_width` · По умолчанию `0`

Ширина нижней границы.

<a id="entry-f5e97d2abd569d"></a>

### `border_width_left`

Тип `int` · Запись `set_border_width` · Чтение `get_border_width` · По умолчанию `0`

Ширина левой границы.

<a id="entry-c0867f7af6546c"></a>

### `border_width_right`

Тип `int` · Запись `set_border_width` · Чтение `get_border_width` · По умолчанию `0`

Ширина границы для правой границы.

<a id="entry-9525f7b46f6efb"></a>

### `border_width_top`

Тип `int` · Запись `set_border_width` · Чтение `get_border_width` · По умолчанию `0`

Ширина верхней границы.

<a id="entry-0d075c0ee8f9ad"></a>

### `corner_detail`

Тип `int` · Запись `set_corner_detail` · Чтение `get_corner_detail` · По умолчанию `8`

Это устанавливает количество вершин, используемых для каждого угла. Более высокие значения приводят к более круглым углам, но требуют больше вычислительной мощности для вычисления. При выборе значения следует учитывать радиус угла (`set_corner_radius_all`).
Для радиусов угла менее 10 должно быть достаточно `4` или `5`. Для радиусов угла менее 30 должно быть достаточно значений между `8` и `12`.
Детализация угла `1` приведет к скошенным углам вместо скругленных, что полезно для некоторых художественных эффектов.

<a id="entry-caef3da2cda4e4"></a>

### `corner_radius_bottom_left`

Тип `int` · Запись `set_corner_radius` · Чтение `get_corner_radius` · По умолчанию `0`

Радиус нижнего левого угла. Если `0`, угол не закруглен.

<a id="entry-654557e0833afe"></a>

### `corner_radius_bottom_right`

Тип `int` · Запись `set_corner_radius` · Чтение `get_corner_radius` · По умолчанию `0`

Радиус нижнего правого угла. Если `0`, угол не закруглен.

<a id="entry-1c8387f1a03815"></a>

### `corner_radius_top_left`

Тип `int` · Запись `set_corner_radius` · Чтение `get_corner_radius` · По умолчанию `0`

Радиус верхнего левого угла. Если `0`, угол не закруглен.

<a id="entry-389f27b44255d2"></a>

### `corner_radius_top_right`

Тип `int` · Запись `set_corner_radius` · Чтение `get_corner_radius` · По умолчанию `0`

Радиус верхнего правого угла. Если `0`, угол не закруглен.

<a id="entry-3c54cc1de00354"></a>

### `draw_center`

Тип `bool` · Запись `set_draw_center` · Чтение `is_draw_center_enabled` · По умолчанию `true`

Включает/выключает отрисовку внутренней части stylebox.

<a id="entry-92feeb4bfe094e"></a>

### `expand_margin_bottom`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет stylebox за пределы прямоугольника управления на нижнем крае. Полезно в сочетании с `border_width_bottom` для рисования границы за пределами прямоугольника управления.
**Примечание:** В отличие от `StyleBox.content_margin_bottom`, `expand_margin_bottom` *не* влияет на размер области нажатия для [Control](type-Control.md). Это может негативно повлиять на удобство использования при неправильном использовании, так как пользователь может попытаться нажать на область StyleBox, которая фактически не может получать щелчки.

<a id="entry-31ae1b6a2fdb25"></a>

### `expand_margin_left`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет stylebox за пределы прямоугольника управления на левом краю. Полезно в сочетании с `border_width_left` для рисования границы за пределами прямоугольника управления.
**Примечание:** В отличие от `StyleBox.content_margin_left`, `expand_margin_left` *не* влияет на размер области нажатия для [Control](type-Control.md). Это может негативно повлиять на удобство использования при неправильном использовании, так как пользователь может попытаться нажать на область StyleBox, которая фактически не может получать щелчки.

<a id="entry-b3f821a280a36b"></a>

### `expand_margin_right`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет stylebox за пределы прямоугольника управления на правом краю. Полезно в сочетании с `border_width_right` для рисования границы за пределами прямоугольника управления.
**Примечание:** В отличие от `StyleBox.content_margin_right`, `expand_margin_right` *не* влияет на размер области нажатия для [Control](type-Control.md). Это может негативно повлиять на удобство использования при неправильном использовании, так как пользователь может попытаться нажать на область StyleBox, которая фактически не может получать щелчки.

<a id="entry-6d321ee8da248c"></a>

### `expand_margin_top`

Тип `float` · Запись `set_expand_margin` · Чтение `get_expand_margin` · По умолчанию `0.0`

Расширяет stylebox за пределы прямоугольника управления на верхнем крае. Полезно в сочетании с `border_width_top` для рисования границы за пределами прямоугольника управления.
**Примечание:** В отличие от `StyleBox.content_margin_top`, `expand_margin_top` *не* влияет на размер области нажатия для [Control](type-Control.md). Это может негативно повлиять на удобство использования при неправильном использовании, так как пользователь может попытаться нажать на область StyleBox, которая фактически не может получать щелчки.

<a id="entry-1d7a4692e73c74"></a>

### `shadow_color`

Тип `Color` · Запись `set_shadow_color` · Чтение `get_shadow_color` · По умолчанию `Color(0, 0, 0, 0.6)`

Цвет тени. Это не имеет никакого эффекта, если `shadow_size` меньше 1.

<a id="entry-a32168903db8b6"></a>

### `shadow_offset`

Тип `Vector2` · Запись `set_shadow_offset` · Чтение `get_shadow_offset` · По умолчанию `Vector2(0, 0)`

Смещение тени в пикселях. Регулирует положение тени относительно stylebox.

<a id="entry-a89da3664e36e7"></a>

### `shadow_size`

Тип `int` · Запись `set_shadow_size` · Чтение `get_shadow_size` · По умолчанию `0`

Размер тени в пикселях.

<a id="entry-85c8777a554658"></a>

### `skew`

Тип `Vector2` · Запись `set_skew` · Чтение `get_skew` · По умолчанию `Vector2(0, 0)`

Если установлено ненулевое значение на любой из осей, `skew` искажает StyleBox по горизонтали и/или вертикали. Это можно использовать для пользовательских интерфейсов в «футуристическом» стиле. Положительные значения наклоняют StyleBox вправо (ось X) и вверх (ось Y), а отрицательные значения наклоняют StyleBox влево (ось X) и вниз (ось Y).
**Примечание:** Чтобы текст не касался краев StyleBox, рассмотрите возможность увеличения поля содержимого [StyleBox](type-StyleBox.md) (см. `StyleBox.content_margin_bottom`). Предпочтительно увеличить поле содержимого вместо поля расширения (см. `expand_margin_bottom`), поскольку увеличение поля расширения не увеличивает размер области нажатия для [Control](type-Control.md).

## Дополнительные методы в дампе Windows

<a id="entry-1b5c4f8caca9db"></a>

### `set_bg_color(color: Color) → void`

[style_box_flat.cpp, строка 54](../source/scene/fedc53084aa32f.html#f2)

Записывает значение свойства `bg_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-87fe2f1abc8189"></a>

### `get_bg_color() → Color`

[style_box_flat.cpp, строка 59](../source/scene/fedc53084aa32f.html#f3)

Возвращает значение свойства `bg_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c4c4832a008ad1"></a>

### `set_border_color(color: Color) → void`

[style_box_flat.cpp, строка 63](../source/scene/fedc53084aa32f.html#f4)

Записывает значение свойства `border_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4bf2205a788599"></a>

### `get_border_color() → Color`

[style_box_flat.cpp, строка 68](../source/scene/fedc53084aa32f.html#f5)

Возвращает значение свойства `border_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1db2c4391a62f9"></a>

### `set_border_blend(blend: bool) → void`

[style_box_flat.cpp, строка 95](../source/scene/fedc53084aa32f.html#f10)

Записывает значение свойства `border_blend`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-962cdb92f864f7"></a>

### `get_border_blend() → bool`

[style_box_flat.cpp, строка 100](../source/scene/fedc53084aa32f.html#f11)

Возвращает значение свойства `border_blend`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2cc730a97fc55e"></a>

### `set_draw_center(draw_center: bool) → void`

[style_box_flat.cpp, строка 167](../source/scene/fedc53084aa32f.html#f22)

Записывает значение свойства `draw_center`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-562f4691262c0f"></a>

### `is_draw_center_enabled() → bool`

[style_box_flat.cpp, строка 172](../source/scene/fedc53084aa32f.html#f23)

Возвращает значение свойства `draw_center`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c8018a098f7c93"></a>

### `set_skew(skew: Vector2) → void`

[style_box_flat.cpp, строка 176](../source/scene/fedc53084aa32f.html#f24)

Записывает значение свойства `skew`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-02913d3a9c0c8d"></a>

### `get_skew() → Vector2`

[style_box_flat.cpp, строка 181](../source/scene/fedc53084aa32f.html#f25)

Возвращает значение свойства `skew`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d6cd275d803cbe"></a>

### `set_shadow_color(color: Color) → void`

[style_box_flat.cpp, строка 185](../source/scene/fedc53084aa32f.html#f26)

Записывает значение свойства `shadow_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fa5265836e5579"></a>

### `get_shadow_color() → Color`

[style_box_flat.cpp, строка 190](../source/scene/fedc53084aa32f.html#f27)

Возвращает значение свойства `shadow_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f1a0d8604c781"></a>

### `set_shadow_size(size: int) → void`

[style_box_flat.cpp, строка 194](../source/scene/fedc53084aa32f.html#f28)

Записывает значение свойства `shadow_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32d7f9319c9d8b"></a>

### `get_shadow_size() → int`

[style_box_flat.cpp, строка 199](../source/scene/fedc53084aa32f.html#f29)

Возвращает значение свойства `shadow_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e3ad7069a36f6e"></a>

### `set_shadow_offset(offset: Vector2) → void`

[style_box_flat.cpp, строка 203](../source/scene/fedc53084aa32f.html#f30)

Записывает значение свойства `shadow_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dcbab7151c6e8c"></a>

### `get_shadow_offset() → Vector2`

[style_box_flat.cpp, строка 208](../source/scene/fedc53084aa32f.html#f31)

Возвращает значение свойства `shadow_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ab060dd668ceb1"></a>

### `set_anti_aliased(anti_aliased: bool) → void`

[style_box_flat.cpp, строка 212](../source/scene/fedc53084aa32f.html#f32)

Записывает значение свойства `anti_aliasing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7fea9dff5e524"></a>

### `is_anti_aliased() → bool`

[style_box_flat.cpp, строка 218](../source/scene/fedc53084aa32f.html#f33)

Возвращает значение свойства `anti_aliasing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-078fee5b930448"></a>

### `set_aa_size(size: float) → void`

[style_box_flat.cpp, строка 222](../source/scene/fedc53084aa32f.html#f34)

Записывает значение свойства `anti_aliasing_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a5df44e621102f"></a>

### `get_aa_size() → float`

[style_box_flat.cpp, строка 227](../source/scene/fedc53084aa32f.html#f35)

Возвращает значение свойства `anti_aliasing_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-946cff127e3678"></a>

### `set_corner_detail(detail: int) → void`

[style_box_flat.cpp, строка 132](../source/scene/fedc53084aa32f.html#f16)

Записывает значение свойства `corner_detail`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e9621945b8818"></a>

### `get_corner_detail() → int`

[style_box_flat.cpp, строка 137](../source/scene/fedc53084aa32f.html#f17)

Возвращает значение свойства `corner_detail`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/style_box_flat.cpp](../source/scene/fedc53084aa32f.html)
