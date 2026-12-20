# CanvasItem

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CanvasItem.xml)

Абстрактный базовый класс для всего, что находится в двумерном пространстве.

Абстрактный базовый класс для всего в 2D-пространстве. Элементы холста располагаются в дереве; дочерние элементы наследуют и расширяют преобразование своего родителя. [CanvasItem](type-CanvasItem.md) расширяется [Control](type-Control.md) для узлов, связанных с GUI, и [Node2D](type-Node2D.md) для 2D-игровых объектов.
Любой [CanvasItem](type-CanvasItem.md) может рисовать. Для этого движок вызывает `queue_redraw`, затем во время простоя будет получена `NOTIFICATION_DRAW` для запроса перерисовки. Благодаря этому элементы холста не нужно перерисовывать в каждом кадре, что значительно повышает производительность. Предоставляется несколько функций для рисования на [CanvasItem](type-CanvasItem.md) (см. функции `draw_*`). Однако их можно использовать только внутри `_draw`, соответствующего ему `Object._notification` или методов, связанных с сигналом `draw`.
Элементы холста рисуются в древовидном порядке на своем слое холста. По умолчанию дочерние элементы находятся поверх своих родителей, поэтому корневой [CanvasItem](type-CanvasItem.md) будет отрисован позади всего. Это поведение можно изменить для каждого элемента.
[CanvasItem](type-CanvasItem.md) может быть скрыт, что также скроет его дочерние элементы. Изменяя различные другие свойства [CanvasItem](type-CanvasItem.md), вы также можете модулировать его цвет (через `modulate` или `self_modulate`), изменять его Z-индекс, режим смешивания и многое другое.
Обратите внимание, что такие свойства, как преобразование, модуляция и видимость, распространяются только на *direct* дочерние узлы [CanvasItem](type-CanvasItem.md). Если между ними есть узел, не являющийся [CanvasItem](type-CanvasItem.md), например [Node](type-Node.md) или [AnimationPlayer](type-AnimationPlayer.md), то узлы [CanvasItem](type-CanvasItem.md) ниже будут иметь независимую позицию и цепочку `modulate`. См. также `top_level`.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Viewport and canvas transforms](../manual/tutorials/2d/2d_transforms.html)
- [Custom drawing in 2D](../manual/tutorials/2d/custom_drawing_in_2d.html)
- [Audio Spectrum Visualizer Demo](https://godotengine.org/asset-library/asset/2762)

## Методы

<a id="entry-6c112830212998"></a>

### `_draw() → void`

Модификаторы `virtual`

Вызывается, когда [CanvasItem](type-CanvasItem.md) был запрошен для перерисовки (после вызова `queue_redraw`, вручную или движком).
Соответствует уведомлению `NOTIFICATION_DRAW` в `Object._notification`.

<a id="entry-ae932d3066a9ab"></a>

### `draw_animation_slice(animation_length: float, slice_begin: float, slice_end: float, offset: float = 0.0) → void`

[canvas_item.cpp, строка 1058](../source/scene/94f921843b8e64.html#f74)

Последующие команды рисования будут игнорироваться, если они не попадают в указанный фрагмент анимации. Это более быстрый способ реализовать анимацию, которая зацикливается на фоне, а не перерисовывается постоянно.

<a id="entry-675a0bca84b075"></a>

### `draw_arc(center: Vector2, radius: float, start_angle: float, end_angle: float, point_count: int, color: Color, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 895](../source/scene/94f921843b8e64.html#f59)

Рисует незаполненную дугу между заданными углами с равномерными значениями `color` и `width` и опциональным сглаживанием (поддерживается только для положительных значений `width`). Чем больше значение `point_count`, тем плавнее кривая. `center` определяется в локальном пространстве. Для эллиптических дуг см. `draw_ellipse_arc`. См. также `draw_circle`.
Если `width` отрицательное, оно будет проигнорировано, и дуга будет нарисована с использованием `RenderingServer.PRIMITIVE_LINE_STRIP`. Это означает, что при масштабировании CanvasItem дуга останется тонкой. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.
Дуга рисуется от `start_angle` к значению `end_angle`, то есть по часовой стрелке, если `start_angle < end_angle`, и против часовой стрелки в противном случае. Прохождение тех же углов, но в обратном порядке, даст ту же дугу. Если абсолютная разница между `start_angle` и `end_angle` больше `@GDScript.TAU` радиан, то рисуется полная окружность (т.е. дуга не будет перекрывать саму себя).

<a id="entry-9a87db8b20b476"></a>

### `draw_char(font: Font, pos: Vector2, char: String, font_size: int = 16, modulate: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[canvas_item.cpp, строка 1147](../source/scene/94f921843b8e64.html#f84)

Модификаторы `const`

Рисует первый символ строки, используя пользовательский шрифт. Если `oversampling` больше нуля, он используется как коэффициент передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра. `pos` определяется в локальном пространстве.

<a id="entry-003ac9b85f3dcf"></a>

### `draw_char_outline(font: Font, pos: Vector2, char: String, font_size: int = 16, size: int = -1, modulate: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[canvas_item.cpp, строка 1156](../source/scene/94f921843b8e64.html#f85)

Модификаторы `const`

Рисует контур первого символа строки, используя заданный шрифт. Если `oversampling` больше нуля, он используется как коэффициент передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра. `pos` определяется в локальном пространстве.

<a id="entry-ffb062dbf11009"></a>

### `draw_circle(position: Vector2, radius: float, color: Color, filled: bool = true, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 982](../source/scene/94f921843b8e64.html#f64)

Рисует круг с `position`, заданным в локальном пространстве. См. также `draw_ellipse`, `draw_arc`, `draw_polyline` и `draw_polygon`.
Если `filled` равен `true`, круг будет залит указанным `color`. Если `filled` равен `false`, круг будет нарисован как обводка с заданными `color` и `width`.
Если `width` отрицательный, будут нарисованы двухточечные примитивы вместо четырехточечных. Это означает, что при масштабировании CanvasItem линии останутся тонкими. Если такое поведение нежелательно, передайте положительный `width`, например `1.0`.
Если `antialiased` равен `true`, к границе будут прикреплены полупрозрачные «перья», делающие контуры плавными.
**Примечание:** Параметр `width` эффективен только в том случае, если `filled` равен `false`.

<a id="entry-22c3254f095af1"></a>

### `draw_colored_polygon(points: PackedVector2Array, color: Color, uvs: PackedVector2Array = PackedVector2Array(), texture: Texture2D = null) → void`

[canvas_item.cpp, строка 1096](../source/scene/94f921843b8e64.html#f77)

Рисует цветной многоугольник с любым количеством точек, выпуклый или вогнутый. Точки в массиве `points` определены в локальном пространстве. В отличие от `draw_polygon`, для всего многоугольника необходимо указать один цвет.
**Примечание:** Если вы часто перерисовываете один и тот же многоугольник с большим количеством вершин, рассмотрите возможность предварительного вычисления триангуляции с помощью `Geometry2D.triangulate_polygon` и использования `draw_mesh`, `draw_multimesh` или `RenderingServer.canvas_item_add_triangle_array`.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-a26b8644a27148"></a>

### `draw_dashed_line(from: Vector2, to: Vector2, color: Color, width: float = -1.0, dash: float = 2.0, aligned: bool = true, antialiased: bool = false) → void`

[canvas_item.cpp, строка 819](../source/scene/94f921843b8e64.html#f54)

Рисует пунктирную линию от одной двухмерной точки к другой заданного цвета и ширины. Позиции `from` и `to` определяются в локальном пространстве. См. также `draw_line`, `draw_multiline` и `draw_polyline`.
Если `width` отрицательный, то будет отрисован двухточечный примитив вместо четырёхточечного. Это означает, что при масштабировании CanvasItem части линии останутся тонкими. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.
`dash` — это длина каждого штриха в пикселях, при этом зазор между штрихами будет такой же длины. Если `aligned` равен `true`, длину первого и последнего штрихов можно укоротить или удлинить, чтобы линия начиналась и заканчивалась точно в точках, заданных `from` и `to`. Оба конца всегда симметричны, если `aligned` равно `true`. Если `aligned` равно `false`, все штрихи будут иметь одинаковую длину, но линия может выглядеть неполной на конце из-за того, что длина штриха не делится нацело на длину линии. Если `aligned` равно `false`, штрихи отображаются полностью.
Если `antialiased` равно `true`, к границе будут добавлены полупрозрачные «перья», что сделает контуры плавными.
**Примечание:** `antialiased` эффективен только в том случае, если `width` больше `0.0`.

<a id="entry-6814452f24ab8e"></a>

### `draw_ellipse(position: Vector2, major: float, minor: float, color: Color, filled: bool = true, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 946](../source/scene/94f921843b8e64.html#f63)

Рисует эллипс с большой полуосью `major` и малой полуосью `minor`. См. также `draw_circle`, `draw_ellipse_arc`, `draw_polyline` и `draw_polygon`.
Если `filled` равно `true`, эллипс будет залит указанным `color`. Если `filled` равно `false`, эллипс будет нарисован в виде обводки с указанными `color` и `width` значениями.
Если `width` отрицательное значение, будут нарисованы двухточечные примитивы вместо четырехточечных. Это означает, что при масштабировании CanvasItem линии останутся тонкими. Если такое поведение нежелательно, передайте положительное значение `width`, например `1.0`.
Если `antialiased` равно `true`, к границе будут прикреплены полупрозрачные «перья», сглаживающие контуры.
**Примечание:** `width` действует только в том случае, если `filled` равно `false`.

<a id="entry-5b43daf92ec227"></a>

### `draw_ellipse_arc(center: Vector2, major: float, minor: float, start_angle: float, end_angle: float, point_count: int, color: Color, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 877](../source/scene/94f921843b8e64.html#f58)

Рисует незаполненную эллиптическую дугу между заданными углами с равномерными значениями `color` и `width` и опциональным сглаживанием (поддерживается только для положительных значений `width`). Чем больше значение `point_count`, тем плавнее кривая. Для круговых дуг см. `draw_arc`. См. также `draw_ellipse`.
Если `width` отрицательное, оно будет проигнорировано, и дуга будет нарисована с использованием `RenderingServer.PRIMITIVE_LINE_STRIP`. Это означает, что при масштабировании CanvasItem дуга останется тонкой. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.
Дуга рисуется от `start_angle` к значению `end_angle`, то есть по часовой стрелке, если `start_angle < end_angle`, и против часовой стрелки в противном случае. Прохождение тех же углов, но в обратном порядке, даст ту же дугу. Если абсолютная разница между `start_angle` и `end_angle` больше `@GDScript.TAU` радиан, то будет нарисован полный эллипс (т.е. дуга не будет перекрывать саму себя).

<a id="entry-6868aac362fd7f"></a>

### `draw_end_animation() → void`

[canvas_item.cpp, строка 1065](../source/scene/94f921843b8e64.html#f75)

После отправки всех фрагментов анимации через `draw_animation_slice` эта функция может быть использована для возврата рисования в состояние по умолчанию (все последующие команды рисования будут видны). Если вас не интересует этот конкретный вариант использования, использование этой функции после отправки фрагментов не требуется.

<a id="entry-ba637d8454bc6c"></a>

### `draw_lcd_texture_rect_region(texture: Texture2D, rect: Rect2, src_rect: Rect2, modulate: Color = Color(1, 1, 1, 1)) → void`

[canvas_item.cpp, строка 1020](../source/scene/94f921843b8e64.html#f69)

Рисует текстурированную прямоугольную область шрифтовой текстуры с субпиксельным сглаживанием LCD в заданной позиции, опционально модулированную цветом. Параметр `rect` определяется в локальном пространстве.
Текстура рисуется с использованием следующей операции смешивания, режим смешивания [CanvasItemMaterial](type-CanvasItemMaterial.md) игнорируется:


```
dst.r = texture.r * modulate.r * modulate.a + dst.r * (1.0 - texture.r * modulate.a);
dst.g = texture.g * modulate.g * modulate.a + dst.g * (1.0 - texture.g * modulate.a);
dst.b = texture.b * modulate.b * modulate.a + dst.b * (1.0 - texture.b * modulate.a);
dst.a = modulate.a + dst.a * (1.0 - modulate.a);
```


**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция отрисовки не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-224fdfc7950210"></a>

### `draw_line(from: Vector2, to: Vector2, color: Color, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 855](../source/scene/94f921843b8e64.html#f55)

Рисует линию от одной 2D точки к другой заданного цвета и ширины. При необходимости можно использовать сглаживание. Позиции `from` и `to` определяются в локальном пространстве. См. также `draw_dashed_line`, `draw_multiline` и `draw_polyline`.
Если `width` отрицательный, то будет нарисован двухточечный примитив вместо четырёхточечного. Это означает, что при масштабировании CanvasItem линия останется тонкой. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.

<a id="entry-4a89df575285d8"></a>

### `draw_mesh(mesh: Mesh, texture: Texture2D, transform: Transform2D = Transform2D(1, 0, 0, 1, 0, 0), modulate: Color = Color(1, 1, 1, 1)) → void`

[canvas_item.cpp, строка 1100](../source/scene/94f921843b8e64.html#f78)

Рисует [Mesh](type-Mesh.md) в 2D, используя предоставленную текстуру. См. [MeshInstance2D](type-MeshInstance2D.md) для получения соответствующей документации. `transform` определяется в локальном пространстве.

**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-29025cf1ddf862"></a>

### `draw_msdf_texture_rect_region(texture: Texture2D, rect: Rect2, src_rect: Rect2, modulate: Color = Color(1, 1, 1, 1), outline: float = 0.0, pixel_range: float = 4.0, scale: float = 1.0) → void`

[canvas_item.cpp, строка 1013](../source/scene/94f921843b8e64.html#f68)

Рисует текстурированную прямоугольную область многоканальной текстуры знакового поля расстояний в заданной позиции, опционально модулированную цветом. Параметр `rect` определяется в локальном пространстве. См. `FontFile.multichannel_signed_distance_field` для получения дополнительной информации и предостережений относительно рендеринга шрифтов MSDF.
Если `outline` положительное значение, значение альфа-канала каждого пикселя в области устанавливается равным максимальному значению истинного расстояния в радиусе `outline`.
Значение `pixel_range` должно совпадать со значением, использованным при генерации текстуры поля расстояний.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-f2ddf0ce7ada8b"></a>

### `draw_multiline(points: PackedVector2Array, color: Color, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 902](../source/scene/94f921843b8e64.html#f60)

Рисует несколько разрозненных линий с одинаковыми параметрами `width` и `color`. Каждая линия определяется двумя последовательными точками из массива `points` в локальном пространстве, т.е. i-й сегмент состоит из `points[2 * i]`, `points[2 * i + 1]` конечных точек. При рисовании большого количества линий это быстрее, чем использование отдельных вызовов `draw_line`. Для рисования взаимосвязанных линий используйте `draw_polyline`.
Если `width` отрицательный, то будут отрисовываться двухточечные примитивы вместо четырёхточечных. Это означает, что при масштабировании CanvasItem линии останутся тонкими. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.
**Примечание:** `antialiased` эффективен только в том случае, если `width` больше `0.0`.

<a id="entry-9afe6a4f164478"></a>

### `draw_multiline_colors(points: PackedVector2Array, colors: PackedColorArray, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 910](../source/scene/94f921843b8e64.html#f61)

Рисует несколько разрозненных линий с равномерной `width` и посегментной раскраской. Каждый сегмент определяется двумя последовательными точками из массива `points` в локальном пространстве и соответствующим цветом из массива `colors`, т.е. i-й сегмент состоит из `points[2 * i]`, `points[2 * i + 1]` конечных точек и имеет цвет `colors*`. При рисовании большого количества линий это быстрее, чем использование отдельных вызовов `draw_line`. Для рисования взаимосвязанных линий используйте `draw_polyline_colors`.
Если `width` отрицательный, то будут отрисовываться двухточечные примитивы вместо четырёхточечных. Это означает, что при масштабировании CanvasItem линии останутся тонкими. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.
**Примечание:** `antialiased` эффективен только в том случае, если `width` больше, чем `0.0`.

<a id="entry-3d17a5742c8b2a"></a>

### `draw_multiline_string(font: Font, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, max_lines: int = -1, modulate: Color = Color(1, 1, 1, 1), brk_flags: int = 3, justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[canvas_item.cpp, строка 1123](../source/scene/94f921843b8e64.html#f81)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `brk_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Разбивает `text` на строки и рисует их с указанным `font` в точке `pos` в локальном пространстве (в верхнем левом углу). Цвет текста будет умножен на `modulate`. Если `width` больше или равен 0, текст будет обрезан, если превысит указанную ширину. Если `oversampling` больше нуля, он используется как коэффициент передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-4f651fa043652c"></a>

### `draw_multiline_string_outline(font: Font, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, max_lines: int = -1, size: int = 1, modulate: Color = Color(1, 1, 1, 1), brk_flags: int = 3, justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[canvas_item.cpp, строка 1139](../source/scene/94f921843b8e64.html#f83)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `brk_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Разбивает `text` на строки и рисует контур текста, используя указанный `font` в точке `pos` в локальном пространстве (в левом верхнем углу). Цвет текста будет умножен на `modulate`. Если `width` больше или равен 0, текст будет обрезан, если превысит указанную ширину. Если `oversampling` больше нуля, он используется как коэффициент передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-709b2fbd8feb72"></a>

### `draw_multimesh(multimesh: MultiMesh, texture: Texture2D) → void`

[canvas_item.cpp, строка 1108](../source/scene/94f921843b8e64.html#f79)

Рисует [MultiMesh](type-MultiMesh.md) в 2D с использованием предоставленной текстуры. См. [MultiMeshInstance2D](type-MultiMeshInstance2D.md) для получения соответствующей документации.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-5d146539ecb158"></a>

### `draw_polygon(points: PackedVector2Array, colors: PackedColorArray, uvs: PackedVector2Array = PackedVector2Array(), texture: Texture2D = null) → void`

[canvas_item.cpp, строка 1072](../source/scene/94f921843b8e64.html#f76)

Рисует сплошной многоугольник с любым количеством точек, выпуклый или вогнутый. В отличие от `draw_colored_polygon`, цвет каждой точки можно изменять индивидуально. Массив `points` определяется в локальном пространстве. См. также `draw_polyline` и `draw_polyline_colors`. Если вам нужна большая гибкость (например, возможность использования костей), используйте `RenderingServer.canvas_item_add_triangle_array` вместо этого.
**Примечание:** Если вы часто перерисовываете один и тот же многоугольник с большим количеством вершин, рассмотрите возможность предварительного вычисления триангуляции с помощью `Geometry2D.triangulate_polygon` и использования `draw_mesh`, `draw_multimesh` или `RenderingServer.canvas_item_add_triangle_array`.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция отрисовки не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-05e99f2bb70eb6"></a>

### `draw_polyline(points: PackedVector2Array, color: Color, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 862](../source/scene/94f921843b8e64.html#f56)

Рисует соединённые отрезки линий с одинаковыми `color` и `width` и опциональным сглаживанием (поддерживается только для положительных значений `width`). Массив `points` определён в локальном пространстве. При рисовании большого количества линий это быстрее, чем использование отдельных вызовов `draw_line`. Для рисования несвязанных линий используйте `draw_multiline`. См. также `draw_polygon`.
Если `width` отрицательный, он будет проигнорирован, и ломаная линия будет отрисована с помощью `RenderingServer.PRIMITIVE_LINE_STRIP`. Это означает, что при масштабировании CanvasItem ломаная линия останется тонкой. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.

<a id="entry-b035818d115cc8"></a>

### `draw_polyline_colors(points: PackedVector2Array, colors: PackedColorArray, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 870](../source/scene/94f921843b8e64.html#f57)

Рисует соединённые отрезки линий с равномерной шириной `width`, поточечной раскраской и опциональным сглаживанием (поддерживается только для положительных значений `width`). Цвета, назначенные точкам линии, соответствуют индексам между `points` и `colors`, т.е. каждый отрезок линии заполняется градиентом между цветами конечных точек. Массив `points` определён в локальном пространстве. При рисовании большого количества линий это быстрее, чем использование отдельных вызовов `draw_line`. Для рисования несвязанных линий используйте `draw_multiline_colors`. См. также `draw_polygon`.
Если `width` отрицательный, он будет проигнорирован, и ломаная линия будет отрисована с помощью `RenderingServer.PRIMITIVE_LINE_STRIP`. Это означает, что при масштабировании CanvasItem ломаная линия останется тонкой. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.

<a id="entry-db561c1d4b70d3"></a>

### `draw_primitive(points: PackedVector2Array, colors: PackedColorArray, uvs: PackedVector2Array, texture: Texture2D = null) → void`

[canvas_item.cpp, строка 1036](../source/scene/94f921843b8e64.html#f71)

Рисует пользовательский примитив. 1 точка для точки, 2 точки для линии, 3 точки для треугольника и 4 точки для четырехугольника. Если указано 0 точек или более 4 точек, ничего не будет нарисовано, и будет выведено сообщение об ошибке. Массив `points` определен в локальном пространстве. См. также `draw_line`, `draw_polyline`, `draw_polygon` и `draw_rect`.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-b4962b928c4753"></a>

### `draw_rect(rect: Rect2, color: Color, filled: bool = true, width: float = -1.0, antialiased: bool = false) → void`

[canvas_item.cpp, строка 917](../source/scene/94f921843b8e64.html#f62)

Рисует прямоугольник. Если `filled` равен `true`, прямоугольник будет залит указанным цветом `color`. Если `filled` равен `false`, прямоугольник будет нарисован обводкой с указанными `color` и `width`. Параметр `rect` задаётся в локальном пространстве. См. также `draw_texture_rect`.
Если `width` отрицательный, то будут отрисовываться двухточечные примитивы вместо четырёхточечных. Это означает, что при масштабировании CanvasItem линии останутся тонкими. Если такое поведение нежелательно, передайте положительное значение `width`, например, `1.0`.
Если `antialiased` равен `true`, к границе будут добавлены полупрозрачные «перья», что сделает контуры плавными.
**Примечание:** `width` эффективен только в том случае, если `filled` имеет значение `false`.
**Примечание:** Незаполненные прямоугольники, нарисованные с отрицательным значением `width`, могут отображаться некорректно. Например, углы могут отсутствовать или быть ярче из-за перекрывающихся линий (для полупрозрачного `color`).

<a id="entry-92c79b471a1d47"></a>

### `draw_set_transform(position: Vector2, rotation: float = 0.0, scale: Vector2 = Vector2(1, 1)) → void`

[canvas_item.cpp, строка 1044](../source/scene/94f921843b8e64.html#f72)

Задаёт пользовательское локальное преобразование для отрисовки через компоненты. Всё, что будет отрисовано после этого, будет преобразовано этим преобразованием.
**Примечание:** `FontFile.oversampling` *не* учитывает `scale`. Это означает, что масштабирование приведёт к размытию или пикселизации растровых (не MSDF) динамических шрифтов. Чтобы текст оставался чётким независимо от масштаба, можно включить рендеринг шрифтов MSDF, включив `ProjectSettings.gui/theme/default_font_multichannel_signed_distance_field` (применяется только к шрифту проекта по умолчанию) или **Multichannel Signed Distance Field** в параметрах импорта DynamicFont для пользовательских шрифтов. Для системных шрифтов `SystemFont.multichannel_signed_distance_field` можно включить в инспекторе.

<a id="entry-2f7e954e3e3240"></a>

### `draw_set_transform_matrix(xform: Transform2D) → void`

[canvas_item.cpp, строка 1052](../source/scene/94f921843b8e64.html#f73)

Задаёт локальное преобразование для рисования через матрицу. Всё, что будет отрисовано после этого, будет преобразовано этим преобразованием.

<a id="entry-2cc84cc872129c"></a>

### `draw_string(font: Font, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, modulate: Color = Color(1, 1, 1, 1), justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[canvas_item.cpp, строка 1115](../source/scene/94f921843b8e64.html#f80)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Рисует `text` с использованием указанного `font` в `pos` локального пространства (нижний левый угол, используя базовую линию шрифта). Цвет текста будет умножен на `modulate`. Если `width` больше или равен 0, текст будет обрезан, если он превышает указанную ширину. Если `oversampling` больше нуля, он используется в качестве коэффициента передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
**Пример:** Рисует «Hello world», используя шрифт по умолчанию проекта:



```gdscript
draw_string(ThemeDB.fallback_font, Vector2(64, 64), "Hello world", HORIZONTAL_ALIGNMENT_LEFT, -1, ThemeDB.fallback_font_size)
```




```csharp
DrawString(ThemeDB.FallbackFont, new Vector2(64, 64), "Hello world", HorizontalAlignment.Left, -1, ThemeDB.FallbackFontSize);
```



См. также `Font.draw_string`.

<a id="entry-a9722c3f6b781a"></a>

### `draw_string_outline(font: Font, pos: Vector2, text: String, alignment: int = 0, width: float = -1, font_size: int = 16, size: int = 1, modulate: Color = Color(1, 1, 1, 1), justification_flags: int = 3, direction: int = 0, orientation: int = 0, oversampling: float = 0.0) → void`

[canvas_item.cpp, строка 1131](../source/scene/94f921843b8e64.html#f82)

Модификаторы `const`

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Рисует контур `text` с заданным `font` в точке `pos` в локальном пространстве (в левом нижнем углу, используя базовую линию шрифта). Цвет текста будет умножен на `modulate`. Если `width` больше или равен 0, текст будет обрезан при превышении заданной ширины. Если `oversampling` больше нуля, он используется как коэффициент передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-73f8ca83b37d98"></a>

### `draw_style_box(style_box: StyleBox, rect: Rect2) → void`

[canvas_item.cpp, строка 1027](../source/scene/94f921843b8e64.html#f70)

Рисует стилизованный прямоугольник. Параметр `rect` определяется в локальном пространстве.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-dbe3984cfb6c06"></a>

### `draw_texture(texture: Texture2D, position: Vector2, modulate: Color = Color(1, 1, 1, 1)) → void`

[canvas_item.cpp, строка 989](../source/scene/94f921843b8e64.html#f65)

Рисует текстуру в заданной позиции. Параметр `position` определяется в локальном пространстве.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция отрисовки не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-2a658579a7cd2b"></a>

### `draw_texture_rect(texture: Texture2D, rect: Rect2, tile: bool, modulate: Color = Color(1, 1, 1, 1), transpose: bool = false) → void`

[canvas_item.cpp, строка 998](../source/scene/94f921843b8e64.html#f66)

Рисует текстурированный прямоугольник в заданной позиции, при необходимости модулированный цветом. Параметр `rect` определяется в локальном пространстве. Если `transpose` имеет значение `true`, координаты X и Y текстуры будут поменяны местами. См. также `draw_rect` и `draw_texture_rect_region`.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-3830f1f0e89808"></a>

### `draw_texture_rect_region(texture: Texture2D, rect: Rect2, src_rect: Rect2, modulate: Color = Color(1, 1, 1, 1), transpose: bool = false, clip_uv: bool = true) → void`

[canvas_item.cpp, строка 1006](../source/scene/94f921843b8e64.html#f67)

Рисует текстурированный прямоугольник из области текстуры (указанной параметром `src_rect`) в заданной позиции в локальном пространстве, опционально модулированный цветом. Если `transpose` имеет значение `true`, координаты X и Y текстуры будут поменяны местами. См. также `draw_texture_rect`.
**Примечание:** Stylebox'ы, текстуры и сетки, хранящиеся только в локальных переменных, **не** следует использовать с этим методом в GDScript, поскольку операция рисования не начинается сразу после вызова этого метода. В GDScript, когда функция с локальными переменными завершается, локальные переменные уничтожаются до начала рендеринга.

<a id="entry-c499c907b6f608"></a>

### `force_update_transform() → void`

[canvas_item.cpp, строка 1385](../source/scene/94f921843b8e64.html#f110)

Заставляет обновить преобразование узла. Не удается, если узел не находится внутри дерева. См. также `get_transform`.
**Примечание:** Из соображений производительности изменения преобразования обычно накапливаются и применяются *один раз* в конце кадра. Обновление также распространяется на дочерние элементы [CanvasItem](type-CanvasItem.md). Поэтому используйте этот метод только тогда, когда вам нужно актуальное преобразование (например, во время физических операций).

<a id="entry-768dfbb71e1da3"></a>

### `get_canvas() → RID`

[canvas_item.cpp, строка 1235](../source/scene/94f921843b8e64.html#f91)

Модификаторы `const`

Возвращает [RID](type-RID.md) холста [World2D](type-World2D.md), на котором зарегистрирован этот узел, используемый в [RenderingServer](type-RenderingServer.md).

<a id="entry-11285c4cd6f50e"></a>

### `get_canvas_item() → RID`

[canvas_item.h, строка 391](../source/scene/00d87cf1d67ca0.html#f15)

Модификаторы `const`

Возвращает внутренний элемент холста [RID](type-RID.md), используемый в [RenderingServer](type-RenderingServer.md) для этого узла.

<a id="entry-f88d77abe1de07"></a>

### `get_canvas_layer_node() → CanvasLayer`

[canvas_item.cpp, строка 1709](../source/scene/94f921843b8e64.html#f121)

Модификаторы `const`

Возвращает [CanvasLayer](type-CanvasLayer.md), содержащий этот узел, или `null`, если узел не находится ни в одном [CanvasLayer](type-CanvasLayer.md).

<a id="entry-af9ef0636f7a72"></a>

### `get_canvas_transform() → Transform2D`

[canvas_item.cpp, строка 1647](../source/scene/94f921843b8e64.html#f114)

Модификаторы `const`

Возвращает преобразование этого узла, преобразованное из зарегистрированной системы координат холста в систему координат его области просмотра. См. также `Node.get_viewport`.

<a id="entry-c24dd761325da0"></a>

### `get_global_mouse_position() → Vector2`

[canvas_item.cpp, строка 1372](../source/scene/94f921843b8e64.html#f108)

Модификаторы `const`

Возвращает глобальную позицию курсора мыши относительно [CanvasLayer](type-CanvasLayer.md), содержащего этот узел.
**Примечание:** Для координат экранного пространства (например, при использовании невстроенного [Popup](type-Popup.md)) можно использовать `DisplayServer.mouse_get_position`.

<a id="entry-168ac676b1f1d3"></a>

### `get_global_transform() → Transform2D`

[canvas_item.cpp, строка 200](../source/scene/94f921843b8e64.html#f13)

Модификаторы `const`

Возвращает глобальную матрицу преобразования этого элемента, т. е. объединенное преобразование до самого верхнего узла [CanvasItem](type-CanvasItem.md). Самый верхний элемент — это [CanvasItem](type-CanvasItem.md), у которого либо нет родителя, либо есть родитель, отличный от [CanvasItem](type-CanvasItem.md), либо включен `top_level`.

<a id="entry-f6eb733800c5aa"></a>

### `get_global_transform_with_canvas() → Transform2D`

[canvas_item.cpp, строка 183](../source/scene/94f921843b8e64.html#f11)

Модификаторы `const`

Возвращает преобразование из локальной системы координат этого [CanvasItem](type-CanvasItem.md) в систему координат [Viewport](type-Viewport.md)-ов.

<a id="entry-cc359b73da7353"></a>

### `get_instance_shader_parameter(name: StringName) → Variant`

[canvas_item.cpp, строка 1341](../source/scene/94f921843b8e64.html#f103)

Модификаторы `const`

Получить значение параметра шейдера, установленное для данного экземпляра.

<a id="entry-737e870af791b0"></a>

### `get_local_mouse_position() → Vector2`

[canvas_item.cpp, строка 1378](../source/scene/94f921843b8e64.html#f109)

Модификаторы `const`

Возвращает положение мыши в этом [CanvasItem](type-CanvasItem.md), используя локальную систему координат этого [CanvasItem](type-CanvasItem.md).

<a id="entry-91a3141513a5a3"></a>

### `get_screen_transform() → Transform2D`

[canvas_item.cpp, строка 194](../source/scene/94f921843b8e64.html#f12)

Модификаторы `const`

Возвращает преобразование этого [CanvasItem](type-CanvasItem.md) в глобальных экранных координатах (т. е. с учетом положения окна). В основном полезно для плагинов редактора.
Эквивалентно `get_global_transform_with_canvas`, если окно встроено (см. `Viewport.gui_embed_subwindows`).

<a id="entry-509fa440f867e9"></a>

### `get_transform() → Transform2D`

Модификаторы `const`

Возвращает матрицу преобразования этого [CanvasItem](type-CanvasItem.md).

<a id="entry-42092676d20153"></a>

### `get_viewport_rect() → Rect2`

[canvas_item.cpp, строка 1229](../source/scene/94f921843b8e64.html#f90)

Модификаторы `const`

Возвращает границы области просмотра этого узла как [Rect2](type-Rect2.md). См. также `Node.get_viewport`.

<a id="entry-1714a4ff104435"></a>

### `get_viewport_transform() → Transform2D`

[canvas_item.cpp, строка 1660](../source/scene/94f921843b8e64.html#f115)

Модификаторы `const`

Возвращает преобразование этого узла, преобразованное из зарегистрированной системы координат холста в систему координат его вьюпорта-эмбеддера. См. также `Viewport.get_final_transform` и `Node.get_viewport`.

<a id="entry-e1cf5822fe7d80"></a>

### `get_visibility_layer_bit(layer: int) → bool`

[canvas_item.cpp, строка 1735](../source/scene/94f921843b8e64.html#f125)

Модификаторы `const`

Возвращает `true`, если слой с указанным индексом установлен в `visibility_layer`.

<a id="entry-7b21b3ce12217f"></a>

### `get_world_2d() → World2D`

[canvas_item.cpp, строка 1265](../source/scene/94f921843b8e64.html#f94)

Модификаторы `const`

Возвращает [World2D](type-World2D.md), в котором зарегистрирован этот узел.
Обычно это то же самое, что и область просмотра этого узла (см. `Node.get_viewport` и `Viewport.find_world_2d`).

<a id="entry-89f45edb10a555"></a>

### `hide() → void`

[canvas_item.cpp, строка 128](../source/scene/94f921843b8e64.html#f7)

Скрыть [CanvasItem](type-CanvasItem.md), если он в данный момент виден. Это эквивалентно установке `visible` на `false`.

<a id="entry-3947922e34aef8"></a>

### `is_local_transform_notification_enabled() → bool`

[canvas_item.cpp, строка 1676](../source/scene/94f921843b8e64.html#f117)

Модификаторы `const`

Возвращает `true`, если узел получает `NOTIFICATION_LOCAL_TRANSFORM_CHANGED` всякий раз, когда изменяется его локальное преобразование. Это включается с помощью `set_notify_local_transform`.

<a id="entry-5258ed9a6e8ac6"></a>

### `is_transform_notification_enabled() → bool`

[canvas_item.cpp, строка 1695](../source/scene/94f921843b8e64.html#f119)

Модификаторы `const`

Возвращает `true`, если узел получает `NOTIFICATION_TRANSFORM_CHANGED` всякий раз, когда изменяется его глобальное преобразование. Это включается с помощью `set_notify_transform`.

<a id="entry-55717c6b8ffaf8"></a>

### `is_visible_in_tree() → bool`

[canvas_item.cpp, строка 72](../source/scene/94f921843b8e64.html#f2)

Модификаторы `const`

Возвращает `true`, если узел присутствует в [SceneTree](type-SceneTree.md), его свойство `visible` равно `true` и все его предки также видны. Если какой-либо предок скрыт, этот узел не будет виден в дереве сцены и, следовательно, не будет отрисован (см. `_draw`).
Видимость проверяется только в родительских узлах, которые наследуются от [CanvasItem](type-CanvasItem.md), [CanvasLayer](type-CanvasLayer.md) и [Window](type-Window.md). Если родительский узел имеет любой другой тип (например, [Node](type-Node.md), [AnimationPlayer](type-AnimationPlayer.md) или [Node3D](type-Node3D.md)), он считается видимым.
**Примечание:** Этот метод не учитывает `visibility_layer`, поэтому даже если этот метод возвращает `true`, узел может оказаться неотрисованным.

<a id="entry-a535ae4beee203"></a>

### `make_canvas_position_local(viewport_point: Vector2) → Vector2`

[canvas_item.cpp, строка 1355](../source/scene/94f921843b8e64.html#f106)

Модификаторы `const`

Преобразует `viewport_point` из координат области просмотра в локальные координаты этого узла.
Для противоположной операции используйте `get_global_transform_with_canvas`.


```
var viewport_point = get_global_transform_with_canvas() * local_point
```

<a id="entry-ad3656d4a109e9"></a>

### `make_input_local(event: InputEvent) → InputEvent`

[canvas_item.cpp, строка 1364](../source/scene/94f921843b8e64.html#f107)

Модификаторы `const`

Возвращает копию заданного `event` с его координатами, преобразованными из глобального пространства в локальное пространство этого [CanvasItem](type-CanvasItem.md). Если это невозможно, возвращает тот же [InputEvent](type-InputEvent.md) без изменений.

<a id="entry-7d41c88f0b5d3d"></a>

### `move_to_front() → void`

[canvas_item.cpp, строка 567](../source/scene/94f921843b8e64.html#f27)

Перемещает этот узел ниже его братьев и сестер, обычно заставляя узел рисоваться поверх своих братьев и сестер. Ничего не делает, если у этого узла нет родителя. См. также `Node.move_child`.

<a id="entry-46d9c0ca24707a"></a>

### `queue_redraw() → void`

[canvas_item.cpp, строка 553](../source/scene/94f921843b8e64.html#f26)

Ставит в очередь [CanvasItem](type-CanvasItem.md) для перерисовки. Во время простоя, если [CanvasItem](type-CanvasItem.md) виден, отправляется `NOTIFICATION_DRAW` и вызывается `_draw`. Это происходит только **один раз** за кадр, даже если этот метод вызывался несколько раз.

<a id="entry-4c215e8300dc38"></a>

### `set_instance_shader_parameter(name: StringName, value: Variant) → void`

[canvas_item.cpp, строка 1325](../source/scene/94f921843b8e64.html#f102)

Установите значение шейдерной униформы только для этого экземпляра ([per-instance uniform](../manual/tutorials/shaders/shader_reference/shading_language.html#per-instance-uniforms)). См. также `ShaderMaterial.set_shader_parameter`, чтобы назначить униформу для всех экземпляров, использующих один и тот же [ShaderMaterial](type-ShaderMaterial.md).
**Примечание:** Чтобы шейдерную униформу можно было назначать для каждого экземпляра, она *должна* быть определена с помощью `instance uniform ...`, а не `uniform ...` в коде шейдера.
**Примечание:** `name` чувствительна к регистру и должна точно соответствовать имени униформы в коде (а не заглавному имени в инспекторе).

<a id="entry-2a242520462bb7"></a>

### `set_notify_local_transform(enable: bool) → void`

[canvas_item.cpp, строка 1671](../source/scene/94f921843b8e64.html#f116)

Если `true`, узел будет получать `NOTIFICATION_LOCAL_TRANSFORM_CHANGED` всякий раз, когда его локальное преобразование изменяется.
**Примечание:** Многие элементы холста, такие как [Bone2D](type-Bone2D.md) или [CollisionShape2D](type-CollisionShape2D.md), автоматически включают это для правильной работы.

<a id="entry-8d3322fef24b2d"></a>

### `set_notify_transform(enable: bool) → void`

[canvas_item.cpp, строка 1681](../source/scene/94f921843b8e64.html#f118)

Если `true`, узел будет получать `NOTIFICATION_TRANSFORM_CHANGED` всякий раз, когда изменяется его глобальное преобразование.
**Примечание:** Многие элементы холста, такие как [Camera2D](type-Camera2D.md) или [Light2D](type-Light2D.md), автоматически включают эту функцию для корректной работы.

<a id="entry-f6f8e8a0b7c425"></a>

### `set_visibility_layer_bit(layer: int, enabled: bool) → void`

[canvas_item.cpp, строка 1725](../source/scene/94f921843b8e64.html#f124)

Установить/сбросить отдельные биты на слое видимости рендеринга. Это упрощает редактирование слоя видимости этого [CanvasItem](type-CanvasItem.md).

<a id="entry-b037425d4b3781"></a>

### `show() → void`

[canvas_item.cpp, строка 123](../source/scene/94f921843b8e64.html#f6)

Показывать [CanvasItem](type-CanvasItem.md), если он в данный момент скрыт. Это эквивалентно установке `visible` на `true`.
**Примечание:** Для элементов управления, которые наследуют [Popup](type-Popup.md), правильный способ сделать их видимыми — вызвать одну из нескольких функций `popup*()`.

## Свойства

<a id="entry-416d317f1abf57"></a>

### `clip_children`

Тип `int` · Запись `set_clip_children_mode` · Чтение `get_clip_children_mode` · Перечисление `CanvasItem.ClipChildrenMode` · По умолчанию `0`

Режим, в котором этот узел обрезает свои дочерние элементы, действуя как маска.
**Примечание:** Узлы обрезания не могут быть вложенными или помещены в [CanvasGroup](type-CanvasGroup.md). Если предок этого узла обрезает свои дочерние элементы или является [CanvasGroup](type-CanvasGroup.md), то режим обрезания этого узла должен быть установлен на `CLIP_CHILDREN_DISABLED`, чтобы избежать непредвиденного поведения.

<a id="entry-a76e57e318a791"></a>

### `light_mask`

Тип `int` · Запись `set_light_mask` · Чтение `get_light_mask` · По умолчанию `1`

Слои рендеринга, в которых этот [CanvasItem](type-CanvasItem.md) реагирует на узлы [Light2D](type-Light2D.md).

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

Материал, примененный к этому [CanvasItem](type-CanvasItem.md).

<a id="entry-0504083c2bc9ba"></a>

### `modulate`

Тип `Color` · Запись `set_modulate` · Чтение `get_modulate` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Цвет, примененный к этому [CanvasItem](type-CanvasItem.md). Это свойство влияет на дочерние [CanvasItem](type-CanvasItem.md), в отличие от `self_modulate`, которое влияет только на сам узел.

<a id="entry-a82017a8a2d870"></a>

### `oversampling_with_scale`

Тип `int` · Запись `set_oversampling_with_scale` · Чтение `get_oversampling_with_scale` · Перечисление `CanvasItem.OversamplingWithScale` · По умолчанию `0`

Если включено, передискретизация для этого [CanvasItem](type-CanvasItem.md) автоматически корректируется в соответствии с масштабом.

<a id="entry-58474aa08bca85"></a>

### `self_modulate`

Тип `Color` · Запись `set_self_modulate` · Чтение `get_self_modulate` · По умолчанию `Color(1, 1, 1, 1)`

Цвет, примененный к этому [CanvasItem](type-CanvasItem.md). Это свойство **не** влияет на дочерние [CanvasItem](type-CanvasItem.md), в отличие от `modulate`, которое влияет как на сам узел, так и на его дочерние элементы.
**Примечание:** Внутренние дочерние элементы также не затрагиваются этим свойством (см. параметр `include_internal` в `Node.add_child`). Для встроенных узлов это включает ползунки в [ColorPicker](type-ColorPicker.md) и панель вкладок в [TabContainer](type-TabContainer.md).

<a id="entry-8c596ea5e443b8"></a>

### `show_behind_parent`

Тип `bool` · Запись `set_draw_behind_parent` · Чтение `is_draw_behind_parent_enabled` · По умолчанию `false`

Если `true`, этот узел отрисовывается позади своего родителя.

<a id="entry-7c982369afb62a"></a>

### `texture_filter`

Тип `int` · Запись `set_texture_filter` · Чтение `get_texture_filter` · Перечисление `CanvasItem.TextureFilter` · По умолчанию `0`

Режим фильтрации, используемый для рендеринга текстур этого [CanvasItem](type-CanvasItem.md).

<a id="entry-f8fe227b6a1cd5"></a>

### `texture_repeat`

Тип `int` · Запись `set_texture_repeat` · Чтение `get_texture_repeat` · Перечисление `CanvasItem.TextureRepeat` · По умолчанию `0`

Режим повторения, используемый для отрисовки текстур этого [CanvasItem](type-CanvasItem.md). Он влияет на то, что происходит при выборке текстуры за пределами её границ, например, путём установки `Sprite2D.region_rect` большего размера, чем текстура, или назначения UV-точек [Polygon2D](type-Polygon2D.md) за пределами текстуры.
**Примечание:** [TextureRect](type-TextureRect.md) не подвержен влиянию `texture_repeat`, поскольку использует собственную реализацию повторения текстуры.

<a id="entry-2ab7eb6bdd0440"></a>

### `top_level`

Тип `bool` · Запись `set_as_top_level` · Чтение `is_set_as_top_level` · По умолчанию `false`

Если `true`, этот [CanvasItem](type-CanvasItem.md) *не* унаследует свое преобразование от родительских [CanvasItem](type-CanvasItem.md). Его порядок отрисовки также будет изменен, чтобы он отрисовывался поверх других [CanvasItem](type-CanvasItem.md), у которых `top_level` не установлен на `true`. [CanvasItem](type-CanvasItem.md) будет фактически действовать так, как если бы он был помещен в качестве дочернего элемента пустого [Node](type-Node.md).

<a id="entry-03bb91bb584f5e"></a>

### `use_parent_material`

Тип `bool` · Запись `set_use_parent_material` · Чтение `get_use_parent_material` · По умолчанию `false`

Если `true`, то в качестве материала этого узла используется `material` родительского [CanvasItem](type-CanvasItem.md).

<a id="entry-83f866aafea959"></a>

### `visibility_layer`

Тип `int` · Запись `set_visibility_layer` · Чтение `get_visibility_layer` · По умолчанию `1`

Слой рендеринга, в котором этот [CanvasItem](type-CanvasItem.md) отображается узлами [Viewport](type-Viewport.md). [Viewport](type-Viewport.md) будет отображать [CanvasItem](type-CanvasItem.md), если он и все его родительские элементы используют общий слой с маской отсечения холста [Viewport](type-Viewport.md).
**Примечание:** [CanvasItem](type-CanvasItem.md) не наследует слои видимости своих родителей. Это означает, что если родительский [CanvasItem](type-CanvasItem.md) не имеет всех тех же слоев, что и его дочерний элемент, дочерний элемент может быть невидим, даже если и родительский, и дочерний элементы имеют параметр `visible` со значением `true`. Например, если родительский элемент имеет слой 1, а дочерний элемент — слой 2, дочерний элемент не будет виден в [Viewport](type-Viewport.md) с маской отсечения холста, установленной на слой 1 или 2 (см. `Viewport.canvas_cull_mask`). Чтобы обеспечить видимость как родительского, так и дочернего элемента, родительский элемент должен иметь слои 1 и 2, или же у дочернего элемента должен быть параметр `top_level` со значением `true`.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `is_visible` · По умолчанию `true`

Если `true`, этот [CanvasItem](type-CanvasItem.md) может быть нарисован. Будет ли этот [CanvasItem](type-CanvasItem.md) нарисован на самом деле, зависит от видимости всех его предков [CanvasItem](type-CanvasItem.md). Другими словами: этот [CanvasItem](type-CanvasItem.md) будет нарисован, когда `is_visible_in_tree` вернет `true` и все предки [CanvasItem](type-CanvasItem.md) разделят по крайней мере один `visibility_layer` с этим [CanvasItem](type-CanvasItem.md).
**Примечание:** Для элементов управления, которые наследуют [Popup](type-Popup.md), правильный способ сделать их видимыми — вызвать вместо этого одну из нескольких функций `popup*()`.

<a id="entry-e346c13f14515c"></a>

### `y_sort_enabled`

Тип `bool` · Запись `set_y_sort_enabled` · Чтение `is_y_sort_enabled` · По умолчанию `false`

Если `true`, этот и дочерние узлы [CanvasItem](type-CanvasItem.md) с более высокой позицией Y отображаются перед узлами с более низкой позицией Y. Если `false`, этот и дочерние узлы [CanvasItem](type-CanvasItem.md) отображаются нормально в порядке дерева сцены.
При включенной сортировке Y на родительском узле ('A'), но отключенной на дочернем узле ('B'), дочерний узел ('B') сортируется, но его дочерние узлы ('C1', 'C2' и т. д.) отображаются вместе на той же позиции Y, что и дочерний узел ('B'). Это позволяет организовать порядок рендеринга сцены, не изменяя дерево сцены.
Узлы сортируются относительно друг друга, только если они находятся на одном и том же `z_index`.

<a id="entry-f5ac79987eddc7"></a>

### `z_as_relative`

Тип `bool` · Запись `set_z_as_relative` · Чтение `is_z_relative` · По умолчанию `true`

Если `true`, конечный Z-индекс этого узла относится к Z-индексу его родителя.
Например, если `z_index` равен `2`, а конечный Z-индекс его родителя равен `3`, то конечный Z-индекс этого узла будет равен `5` (`2 + 3`).

<a id="entry-c2cca2f4f89b6c"></a>

### `z_index`

Тип `int` · Запись `set_z_index` · Чтение `get_z_index` · По умолчанию `0`

Порядок, в котором отрисовывается этот узел. Узел с более высоким индексом Z будет отображаться поверх других. Должен быть между `RenderingServer.CANVAS_ITEM_Z_MIN` и `RenderingServer.CANVAS_ITEM_Z_MAX` (включительно).
**Примечание:** Индекс Z **не** влияет на порядок обработки узлов [CanvasItem](type-CanvasItem.md) или способ обработки событий ввода. Это особенно важно иметь в виду для узлов [Control](type-Control.md).

## Сигналы

<a id="entry-f55dbc2da3b341"></a>

### `draw()`

Вызывается, когда [CanvasItem](type-CanvasItem.md) должен перерисоваться, *после* соответствующего уведомления `NOTIFICATION_DRAW` и *до* вызова `_draw`.
**Примечание:** Отложенные соединения не позволяют рисовать через методы `draw_*`.

<a id="entry-3c5740a8c26a8d"></a>

### `hidden()`

Выдается, когда этот узел становится скрытым, т.е. он больше не виден в дереве (см. `is_visible_in_tree`).

<a id="entry-b02dff1e52a8f3"></a>

### `item_rect_changed()`

[canvas_item.cpp, строка 761](../source/scene/94f921843b8e64.html#f46)

Вызывается при изменении границ [CanvasItem](type-CanvasItem.md) (положения или размера) или при выполнении действия, которое могло повлиять на эти границы (например, изменение `Sprite2D.texture`).

<a id="entry-f87590c59f05de"></a>

### `visibility_changed()`

Выдается при изменении видимости [CanvasItem](type-CanvasItem.md), либо из-за изменения его собственного свойства `visible`, либо из-за изменения его видимости в дереве (см. `is_visible_in_tree`). 
Этот сигнал выдается *после* связанного уведомления `NOTIFICATION_VISIBILITY_CHANGED`.

## Константы и перечисления

<a id="entry-de1b90fddf44c9"></a>

### `NOTIFICATION_TRANSFORM_CHANGED`

Значение `2000`

Уведомление получено, когда изменяется глобальное преобразование этого узла, если `is_transform_notification_enabled` равно `true`. См. также `set_notify_transform` и `get_transform`.
**Примечание:** Многие элементы холста, такие как [Camera2D](type-Camera2D.md) или [CollisionObject2D](type-CollisionObject2D.md), автоматически включают это для корректной работы.

<a id="entry-1f2071a11685e3"></a>

### `NOTIFICATION_LOCAL_TRANSFORM_CHANGED`

Значение `35`

Уведомление получено, когда изменяется преобразование этого узла, если `is_local_transform_notification_enabled` равно `true`. Это не получено, когда изменяется преобразование родительского [Node2D](type-Node2D.md). См. также `set_notify_local_transform`.
**Примечание:** Многие элементы холста, такие как [Camera2D](type-Camera2D.md) или [CollisionShape2D](type-CollisionShape2D.md), автоматически включают это для корректной работы.

<a id="entry-67fc09c1c35e9c"></a>

### `NOTIFICATION_DRAW`

Значение `30`

[CanvasItem](type-CanvasItem.md) запрашивается для рисования (см. `_draw`).

<a id="entry-6038318353f188"></a>

### `NOTIFICATION_VISIBILITY_CHANGED`

Значение `31`

Уведомление получено, когда видимость этого узла изменяется (см. `visible` и `is_visible_in_tree`).
Это уведомление получено *до* связанного сигнала `visibility_changed`.

<a id="entry-c8d735f187fec3"></a>

### `NOTIFICATION_ENTER_CANVAS`

Значение `32`

[CanvasItem](type-CanvasItem.md) вошел в холст.

<a id="entry-1b27a44a2f070f"></a>

### `NOTIFICATION_EXIT_CANVAS`

Значение `33`

[CanvasItem](type-CanvasItem.md) вышел за пределы холста.
Это уведомление отправляется в обратном порядке.

<a id="entry-76cf66d09ed939"></a>

### `NOTIFICATION_WORLD_2D_CHANGED`

Значение `36`

Уведомление получено, когда этот [CanvasItem](type-CanvasItem.md) зарегистрирован в новом [World2D](type-World2D.md) (см. `get_world_2d`).

<a id="entry-58494488308a7c"></a>

### `TEXTURE_FILTER_PARENT_NODE`

Значение `0` · Перечисление `TextureFilter`

[CanvasItem](type-CanvasItem.md) унаследует фильтр от своего родителя.

<a id="entry-71b6f46f757fad"></a>

### `TEXTURE_FILTER_NEAREST`

Значение `1` · Перечисление `TextureFilter`

Фильтр текстуры считывает только ближайший пиксель. Это делает текстуру пикселизированной вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-a5bfb8ca22da7c"></a>

### `TEXTURE_FILTER_LINEAR`

Значение `2` · Перечисление `TextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя. Это делает текстуру гладкой вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-e6b4b1bd60fdce"></a>

### `TEXTURE_FILTER_NEAREST_WITH_MIPMAPS`

Значение `3` · Перечисление `TextureFilter`

Фильтр текстуры считывает данные с ближайшего пикселя и смешивает данные между двумя ближайшими mip-картами (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру пикселизированной вблизи и гладкой на расстоянии. 
Используйте это для текстур, не являющихся пиксельным искусством, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-a7daa0472bca52"></a>

### `TEXTURE_FILTER_LINEAR_WITH_MIPMAPS`

Значение `4` · Перечисление `TextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя и ближайшие 2 mip-карты (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру гладкой вблизи и гладкой на расстоянии. 
Используйте это для текстур непиксельной графики, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-e2db7e4594cb52"></a>

### `TEXTURE_FILTER_NEAREST_WITH_MIPMAPS_ANISOTROPIC`

Значение `5` · Перечисление `TextureFilter`

Текстурный фильтр считывает данные с ближайшего пикселя и смешивает два mip-текстурных отображения (или использует ближайшее mip-текстурное отображение, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`) на основе угла между поверхностью и видом камеры. Это делает текстуру пикселизированной вблизи и гладкой на расстоянии. Анизотропная фильтрация улучшает качество текстуры на поверхностях, которые почти совпадают с камерой, но работает немного медленнее. Уровень анизотропной фильтрации можно изменить, настроив `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.
**Примечание:** Этот текстурный фильтр редко бывает полезен в 2D-проектах. `TEXTURE_FILTER_NEAREST_WITH_MIPMAPS` обычно более подходит в этом случае.

<a id="entry-62f30fdc70285c"></a>

### `TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC`

Значение `6` · Перечисление `TextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя и смешивает 2 mip-карты (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`) на основе угла между поверхностью и видом камеры. Это делает текстуру гладкой вблизи и гладкой на расстоянии. Анизотропная фильтрация улучшает качество текстуры на поверхностях, которые почти совпадают с камерой, но немного медленнее. Уровень анизотропной фильтрации можно изменить, настроив `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.
**Примечание:** Этот фильтр текстуры редко полезен в 2D-проектах. `TEXTURE_FILTER_LINEAR_WITH_MIPMAPS` обычно более подходит в этом случае.

<a id="entry-8c2c0bc613d71c"></a>

### `TEXTURE_FILTER_MAX`

Значение `7` · Перечисление `TextureFilter`

Представляет размер перечисления `TextureFilter`.

<a id="entry-611692154131f3"></a>

### `TEXTURE_REPEAT_PARENT_NODE`

Значение `0` · Перечисление `TextureRepeat`

[CanvasItem](type-CanvasItem.md) наследует режим повторения от родительского узла.

<a id="entry-4fe566601a4f16"></a>

### `TEXTURE_REPEAT_DISABLED`

Значение `1` · Перечисление `TextureRepeat`

Текстура не повторяется. Выборка текстуры за пределами её границ приведёт к "растяжению" граничных пикселей. Этого можно избежать, обеспечив полностью прозрачную границу шириной в 1 пиксель с каждой стороны текстуры.

<a id="entry-1a0c1fddf3f122"></a>

### `TEXTURE_REPEAT_ENABLED`

Значение `2` · Перечисление `TextureRepeat`

Текстура повторяется при превышении размера текстуры.

<a id="entry-c0fbceb7402ce4"></a>

### `TEXTURE_REPEAT_MIRROR`

Значение `3` · Перечисление `TextureRepeat`

Текстура повторяется при превышении размера текстуры в "плиточном режиме 2×2". Повторяющиеся текстуры в четных позициях зеркально отражаются.

<a id="entry-f9fea1d4ac684f"></a>

### `TEXTURE_REPEAT_MAX`

Значение `4` · Перечисление `TextureRepeat`

Представляет размер перечисления `TextureRepeat`.

<a id="entry-d111e902ea1a4c"></a>

### `CLIP_CHILDREN_DISABLED`

Значение `0` · Перечисление `ClipChildrenMode`

Дочерние элементы рисуются поверх этого узла и не обрезаются.

<a id="entry-acf2c5f54d44da"></a>

### `CLIP_CHILDREN_ONLY`

Значение `1` · Перечисление `ClipChildrenMode`

Этот узел используется как маска и **не** рисуется. Маска основана на альфа-канале этого узла: непрозрачные пиксели сохраняются, прозрачные пиксели отбрасываются, а полупрозрачные пиксели смешиваются в соответствии с их непрозрачностью. Потомки обрезаются по рисуемой области этого узла.

<a id="entry-13abe82ffe2794"></a>

### `CLIP_CHILDREN_AND_DRAW`

Значение `2` · Перечисление `ClipChildrenMode`

Этот узел используется как маска и также рисуется. Маска основана на альфа-канале этого узла: непрозрачные пиксели сохраняются, прозрачные пиксели отбрасываются, а полупрозрачные пиксели смешиваются в соответствии с их непрозрачностью. Дочерние элементы обрезаются по рисуемой области родителя.

<a id="entry-e5b892293ec0de"></a>

### `CLIP_CHILDREN_MAX`

Значение `3` · Перечисление `ClipChildrenMode`

Представляет размер перечисления `ClipChildrenMode`.

<a id="entry-9ffe7d22f86b68"></a>

### `OVERSAMPLING_WITH_SCALE_PARENT_NODE`

Значение `0` · Перечисление `OversamplingWithScale`

Этот [CanvasItem](type-CanvasItem.md) унаследует режим передискретизации от своего родительского объекта.

<a id="entry-20799d62ffe6ec"></a>

### `OVERSAMPLING_WITH_SCALE_DISABLED`

Значение `1` · Перечисление `OversamplingWithScale`

Передискретизация не зависит от масштаба [CanvasItem](type-CanvasItem.md) и равна передискретизации [Viewport](type-Viewport.md).

<a id="entry-67b413f349b2fe"></a>

### `OVERSAMPLING_WITH_SCALE_ENABLED`

Значение `2` · Перечисление `OversamplingWithScale`

Передискретизация представляет собой произведение масштаба [CanvasItem](type-CanvasItem.md) и передискретизации [Viewport](type-Viewport.md).

<a id="entry-c7b6e46e8a8298"></a>

### `OVERSAMPLING_WITH_SCALE_MAX`

Значение `3` · Перечисление `OversamplingWithScale`

Представляет размер перечисления `OversamplingWithScale`.

## Дополнительные методы в дампе Windows

<a id="entry-a5982e8e3c6cfd"></a>

### `set_visible(visible: bool) → void`

[canvas_item.cpp, строка 86](../source/scene/94f921843b8e64.html#f4)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-925fb636226aab"></a>

### `is_visible() → bool`

[canvas_item.cpp, строка 133](../source/scene/94f921843b8e64.html#f8)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-be8825693cbb45"></a>

### `set_as_top_level(enable: bool) → void`

[canvas_item.cpp, строка 601](../source/scene/94f921843b8e64.html#f31)

Записывает значение свойства `top_level`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a916d8249bb892"></a>

### `is_set_as_top_level() → bool`

[canvas_item.cpp, строка 642](../source/scene/94f921843b8e64.html#f34)

Возвращает значение свойства `top_level`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1967519c37c9c6"></a>

### `set_light_mask(light_mask: int) → void`

[canvas_item.cpp, строка 670](../source/scene/94f921843b8e64.html#f38)

Записывает значение свойства `light_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e9fac209c9736"></a>

### `get_light_mask() → int`

[canvas_item.cpp, строка 680](../source/scene/94f921843b8e64.html#f39)

Возвращает значение свойства `light_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-297027da2a69d1"></a>

### `set_modulate(modulate: Color) → void`

[canvas_item.cpp, строка 575](../source/scene/94f921843b8e64.html#f28)

Записывает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdc3011fb29cbd"></a>

### `get_modulate() → Color`

[canvas_item.cpp, строка 585](../source/scene/94f921843b8e64.html#f29)

Возвращает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-094cdea1d94489"></a>

### `set_self_modulate(self_modulate: Color) → void`

[canvas_item.cpp, строка 655](../source/scene/94f921843b8e64.html#f36)

Записывает значение свойства `self_modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-abcc6c1363a317"></a>

### `get_self_modulate() → Color`

[canvas_item.cpp, строка 665](../source/scene/94f921843b8e64.html#f37)

Возвращает значение свойства `self_modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b9996d3415546"></a>

### `set_z_index(z_index: int) → void`

[canvas_item.cpp, строка 769](../source/scene/94f921843b8e64.html#f47)

Записывает значение свойства `z_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e5dee17880469a"></a>

### `get_z_index() → int`

[canvas_item.cpp, строка 791](../source/scene/94f921843b8e64.html#f50)

Возвращает значение свойства `z_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85b29ed5f27077"></a>

### `set_z_as_relative(enable: bool) → void`

[canvas_item.cpp, строка 777](../source/scene/94f921843b8e64.html#f48)

Записывает значение свойства `z_as_relative`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-73d85e0e694a6e"></a>

### `is_z_relative() → bool`

[canvas_item.cpp, строка 786](../source/scene/94f921843b8e64.html#f49)

Возвращает значение свойства `z_as_relative`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b39e5334792bbe"></a>

### `set_y_sort_enabled(enabled: bool) → void`

[canvas_item.cpp, строка 808](../source/scene/94f921843b8e64.html#f52)

Записывает значение свойства `y_sort_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-618c33a2318c5d"></a>

### `is_y_sort_enabled() → bool`

[canvas_item.cpp, строка 814](../source/scene/94f921843b8e64.html#f53)

Возвращает значение свойства `y_sort_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6da7135160a8ce"></a>

### `set_draw_behind_parent(enable: bool) → void`

[canvas_item.cpp, строка 1294](../source/scene/94f921843b8e64.html#f98)

Записывает значение свойства `show_behind_parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-79aae42280fa75"></a>

### `is_draw_behind_parent_enabled() → bool`

[canvas_item.cpp, строка 1303](../source/scene/94f921843b8e64.html#f99)

Возвращает значение свойства `show_behind_parent`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[canvas_item.cpp, строка 1308](../source/scene/94f921843b8e64.html#f100)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[canvas_item.cpp, строка 1350](../source/scene/94f921843b8e64.html#f105)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-be558c3f8017c0"></a>

### `set_use_parent_material(enable: bool) → void`

[canvas_item.cpp, строка 1319](../source/scene/94f921843b8e64.html#f101)

Записывает значение свойства `use_parent_material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e9c412424ed8cf"></a>

### `get_use_parent_material() → bool`

[canvas_item.cpp, строка 1345](../source/scene/94f921843b8e64.html#f104)

Возвращает значение свойства `use_parent_material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5157577efc5403"></a>

### `set_visibility_layer(layer: int) → void`

[canvas_item.cpp, строка 1714](../source/scene/94f921843b8e64.html#f122)

Записывает значение свойства `visibility_layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e2f9aeae310f4"></a>

### `get_visibility_layer() → int`

[canvas_item.cpp, строка 1720](../source/scene/94f921843b8e64.html#f123)

Возвращает значение свойства `visibility_layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b59600adc0453"></a>

### `set_texture_filter(mode: enum::CanvasItem.TextureFilter) → void`

[canvas_item.cpp, строка 1787](../source/scene/94f921843b8e64.html#f129)

Записывает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b65e4a1a62f98e"></a>

### `get_texture_filter() → enum::CanvasItem.TextureFilter`

[canvas_item.cpp, строка 1798](../source/scene/94f921843b8e64.html#f130)

Возвращает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bf718ecf78e14b"></a>

### `set_texture_repeat(mode: enum::CanvasItem.TextureRepeat) → void`

[canvas_item.cpp, строка 1849](../source/scene/94f921843b8e64.html#f134)

Записывает значение свойства `texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7da8a781b019ad"></a>

### `get_texture_repeat() → enum::CanvasItem.TextureRepeat`

[canvas_item.cpp, строка 1884](../source/scene/94f921843b8e64.html#f137)

Возвращает значение свойства `texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-56a3ad94442122"></a>

### `set_clip_children_mode(mode: enum::CanvasItem.ClipChildrenMode) → void`

[canvas_item.cpp, строка 1860](../source/scene/94f921843b8e64.html#f135)

Записывает значение свойства `clip_children`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-735f884e50081b"></a>

### `get_clip_children_mode() → enum::CanvasItem.ClipChildrenMode`

[canvas_item.cpp, строка 1879](../source/scene/94f921843b8e64.html#f136)

Возвращает значение свойства `clip_children`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eed85a1570f36e"></a>

### `set_oversampling_with_scale(enabled: enum::CanvasItem.OversamplingWithScale) → void`

[canvas_item.cpp, строка 363](../source/scene/94f921843b8e64.html#f22)

Записывает значение свойства `oversampling_with_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c8a5cbed6bc21"></a>

### `get_oversampling_with_scale() → enum::CanvasItem.OversamplingWithScale`

[canvas_item.cpp, строка 331](../source/scene/94f921843b8e64.html#f20)

Возвращает значение свойства `oversampling_with_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/canvas_item.compat.inc](../source/scene/d65cbd0c39cc20.html)
- [scene/main/canvas_item.cpp](../source/scene/94f921843b8e64.html)
- [scene/main/canvas_item.h](../source/scene/00d87cf1d67ca0.html)
