# ParallaxLayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ParallaxLayer.xml)

Слой параллакс-прокрутки, который будет использоваться с [ParallaxBackground](type-ParallaxBackground.md).

ParallaxLayer должен быть дочерним элементом узла [ParallaxBackground](type-ParallaxBackground.md). Каждый ParallaxLayer может быть настроен на движение с разной скоростью относительно движения камеры или значения `ParallaxBackground.scroll_offset`.
На дочерние элементы этого узла будет влиять его смещение прокрутки.
**Примечание:** Любые изменения положения и масштаба этого узла, внесенные после его попадания на сцену, будут игнорироваться.

**deprecated** Вместо этого используйте узел [Parallax2D](type-Parallax2D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-3d5f6728f36aca"></a>

### `motion_mirroring`

Тип `Vector2` · Запись `set_mirroring` · Чтение `get_mirroring` · По умолчанию `Vector2(0, 0)`

Интервал в пикселях, с которым [ParallaxLayer](type-ParallaxLayer.md) отрисовывается повторно. Полезно для создания бесконечно прокручивающегося фона. Если ось установлена на `0`, [ParallaxLayer](type-ParallaxLayer.md) будет отрисован только один раз вдоль этого направления.
**Примечание:** Если вы хотите, чтобы повторение с точностью до пикселя соответствовало [Texture2D](type-Texture2D.md), отображаемому дочерним узлом, вы должны учитывать любой масштаб, примененный к текстуре при определении этого интервала. Например, если вы используете дочерний [Sprite2D](type-Sprite2D.md), масштабированный до `0.5`, для отображения текстуры 600x600 и хотите, чтобы этот спрайт непрерывно повторялся по горизонтали, вы должны установить зеркалирование на `Vector2(300, 0)`.
**Примечание:** Если длина оси области просмотра больше, чем в два раза превышает размер повторяющейся оси, она не будет повторяться бесконечно, поскольку слой параллакса рисует только 2 экземпляра слоя в любой момент времени. Окно видимости рассчитывается на основе позиции родительского элемента [ParallaxBackground](type-ParallaxBackground.md), а не собственной позиции слоя. Поэтому, если вы используете зеркалирование, **не** изменяйте позицию [ParallaxLayer](type-ParallaxLayer.md) относительно его родителя. Вместо этого, если вам нужно настроить позицию фона, задайте свойство `CanvasLayer.offset` в родительском элементе [ParallaxBackground](type-ParallaxBackground.md).
**Примечание:** Несмотря на название, слой не будет зеркальным, он будет только повторяться.

<a id="entry-665fdf15aacd60"></a>

### `motion_offset`

Тип `Vector2` · Запись `set_motion_offset` · Чтение `get_motion_offset` · По умолчанию `Vector2(0, 0)`

Смещение ParallaxLayer относительно родительского ParallaxBackground `ParallaxBackground.scroll_offset`.

<a id="entry-ea3f34bd216eb3"></a>

### `motion_scale`

Тип `Vector2` · Запись `set_motion_scale` · Чтение `get_motion_scale` · По умолчанию `Vector2(1, 1)`

Умножает движение ParallaxLayer. Если ось установлена на `0`, она не будет прокручиваться.

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `2`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для ParallaxLayer.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

## Дополнительные методы в дампе Windows

<a id="entry-ba8b036ee052d9"></a>

### `set_motion_scale(scale: Vector2) → void`

[parallax_layer.cpp, строка 38](../source/scene/514943e83ac946.html#f0)

Записывает значение свойства `motion_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6c3a43712217f8"></a>

### `get_motion_scale() → Vector2`

[parallax_layer.cpp, строка 49](../source/scene/514943e83ac946.html#f1)

Возвращает значение свойства `motion_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66ddaae8b5de22"></a>

### `set_motion_offset(offset: Vector2) → void`

[parallax_layer.cpp, строка 53](../source/scene/514943e83ac946.html#f2)

Записывает значение свойства `motion_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bfe971d301cd45"></a>

### `get_motion_offset() → Vector2`

[parallax_layer.cpp, строка 64](../source/scene/514943e83ac946.html#f3)

Возвращает значение свойства `motion_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-75b256ceb1d360"></a>

### `set_mirroring(mirror: Vector2) → void`

[parallax_layer.cpp, строка 83](../source/scene/514943e83ac946.html#f5)

Записывает значение свойства `motion_mirroring`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f5fbf319c329e7"></a>

### `get_mirroring() → Vector2`

[parallax_layer.cpp, строка 89](../source/scene/514943e83ac946.html#f6)

Возвращает значение свойства `motion_mirroring`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/parallax_layer.cpp](../source/scene/514943e83ac946.html)
