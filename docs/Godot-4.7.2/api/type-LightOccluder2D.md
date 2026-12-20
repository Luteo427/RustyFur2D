# LightOccluder2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LightOccluder2D.xml)

Закрывает свет, отбрасываемый Light2D, отбрасывая тени.

Закрывает свет, отбрасываемый Light2D, отбрасывая тени. LightOccluder2D должен быть снабжен [OccluderPolygon2D](type-OccluderPolygon2D.md) для вычисления тени.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D lights and shadows](../manual/tutorials/2d/2d_lights_and_shadows.html)

## Свойства

<a id="entry-a519dae0810b5b"></a>

### `occluder`

Тип `OccluderPolygon2D` · Запись `set_occluder_polygon` · Чтение `get_occluder_polygon`

[OccluderPolygon2D](type-OccluderPolygon2D.md) используется для вычисления тени.

<a id="entry-ae9ed371d3d9e6"></a>

### `occluder_light_mask`

Тип `int` · Запись `set_occluder_light_mask` · Чтение `get_occluder_light_mask` · По умолчанию `1`

Маска окклюдера LightOccluder2D. LightOccluder2D будет отбрасывать тени только от Light2D, имеющих такую же маску(и) освещения.

<a id="entry-9eb15e7a974e54"></a>

### `sdf_collision`

Тип `bool` · Запись `set_as_sdf_collision` · Чтение `is_set_as_sdf_collision` · По умолчанию `true`

Если включено, окклюдер станет частью генерируемого в реальном времени поля расстояния со знаком, которое можно использовать в пользовательских шейдерах.

## Дополнительные методы в дампе Windows

<a id="entry-91c5d42b30ccb2"></a>

### `set_occluder_polygon(polygon: OccluderPolygon2D) → void`

[light_occluder_2d.cpp, строка 234](../source/scene/04aa31074fd3f3.html#f17)

Записывает значение свойства `occluder`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e01d20e7274e7"></a>

### `get_occluder_polygon() → OccluderPolygon2D`

[light_occluder_2d.cpp, строка 256](../source/scene/04aa31074fd3f3.html#f18)

Возвращает значение свойства `occluder`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7465abb86af8d4"></a>

### `set_occluder_light_mask(mask: int) → void`

[light_occluder_2d.cpp, строка 260](../source/scene/04aa31074fd3f3.html#f19)

Записывает значение свойства `occluder_light_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59cf2b9a13a5ea"></a>

### `get_occluder_light_mask() → int`

[light_occluder_2d.cpp, строка 265](../source/scene/04aa31074fd3f3.html#f20)

Возвращает значение свойства `occluder_light_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6972ba72bc276d"></a>

### `set_as_sdf_collision(enable: bool) → void`

[light_occluder_2d.cpp, строка 283](../source/scene/04aa31074fd3f3.html#f22)

Записывает значение свойства `sdf_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1b90ba10961f4d"></a>

### `is_set_as_sdf_collision() → bool`

[light_occluder_2d.cpp, строка 287](../source/scene/04aa31074fd3f3.html#f23)

Возвращает значение свойства `sdf_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/light_occluder_2d.cpp](../source/scene/04aa31074fd3f3.html)
