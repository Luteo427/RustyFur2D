# RetargetModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RetargetModifier3D.xml)

Модификатор для переноса поз родительского скелета (или глобальных поз) на дочерние скелеты в пространстве модели с различными опорами.

Извлекает позу (или глобальную позу) относительно покоя родительского скелета в пространстве модели и переносит ее в дочерний скелет.
Этот модификатор переписывает позу дочернего скелета непосредственно в процессе обновления родительского скелета. Это означает, что он перезаписывает сопоставленную позу кости, установленную в обычном процессе на целевом скелете. Если вы хотите установить позу кости целевого скелета после перенацеливания, вам нужно будет добавить дочерний элемент [SkeletonModifier3D](type-SkeletonModifier3D.md) к целевому скелету и тем самым изменить позу.
**Примечание:** Когда включен `use_global_pose`, даже если это не сопоставленная кость, это может вызвать визуальные проблемы, поскольку глобальная поза применяется, игнорируя позу родительской кости **, если у нее есть сопоставленные дочерние кости**. См. также `use_global_pose`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-7fc17a52bed4fa"></a>

### `is_position_enabled() → bool`

[retarget_modifier_3d.cpp, строка 432](../source/scene/579287c1627111.html#f28)

Модификаторы `const`

Возвращает `истина`, если `enable`.

<a id="entry-a473a0ca7d03f5"></a>

### `is_rotation_enabled() → bool`

[retarget_modifier_3d.cpp, строка 447](../source/scene/579287c1627111.html#f30)

Модификаторы `const`

Возвращает `true`, если `enable` имеет `TRANSFORM_FLAG_ROTATION`.

<a id="entry-61ff49a091db8b"></a>

### `is_scale_enabled() → bool`

[retarget_modifier_3d.cpp, строка 462](../source/scene/579287c1627111.html#f32)

Модификаторы `const`

Возвращает `true`, если `enable` имеет `TRANSFORM_FLAG_SCALE`.

<a id="entry-96f932d46d4d42"></a>

### `set_position_enabled(enabled: bool) → void`

[retarget_modifier_3d.cpp, строка 421](../source/scene/579287c1627111.html#f27)

Устанавливает `TRANSFORM_FLAG_POSITION` в `enable`.

<a id="entry-6f0787c0984ada"></a>

### `set_rotation_enabled(enabled: bool) → void`

[retarget_modifier_3d.cpp, строка 436](../source/scene/579287c1627111.html#f29)

Устанавливает `TRANSFORM_FLAG_ROTATION` в `enable`.

<a id="entry-c746ac0ded5194"></a>

### `set_scale_enabled(enabled: bool) → void`

[retarget_modifier_3d.cpp, строка 451](../source/scene/579287c1627111.html#f31)

Устанавливает `TRANSFORM_FLAG_SCALE` в `enable`.

## Свойства

<a id="entry-f1f6cbc4228464"></a>

### `enable`

Тип `int` · Запись `set_enable_flags` · Чтение `get_enable_flags` · Перечисление `RetargetModifier3D.TransformFlag` · Битовая маска `true` · По умолчанию `7`

Флаги для индивидуального управления процессом преобразования элементов, когда `use_global_pose` отключен.

<a id="entry-320c744c7f07a9"></a>

### `profile`

Тип `SkeletonProfile` · Запись `set_profile` · Чтение `get_profile`

[SkeletonProfile](type-SkeletonProfile.md) для перенацеливания костей с названиями, соответствующими списку костей.

<a id="entry-a8aae35303d4df"></a>

### `use_global_pose`

Тип `bool` · Запись `set_use_global_pose` · Чтение `is_using_global_pose` · По умолчанию `false`

Если `false`, в случае, если целевой скелет имеет меньше костей, чем исходный скелет, преобразование исходной кости-родителя будет проигнорировано.
Вместо этого можно перенацеливаться между моделями с разными формами тела, а положение, поворот и масштаб могут перенацеливаться отдельно.
Если `true`, перенацеливание выполняется с учетом глобальной позы.
В случае, если целевой скелет имеет меньше костей, чем исходный скелет, учитывается преобразование исходной кости-родителя. Однако длина костей между скелетами должна точно совпадать, в противном случае кости будут вынуждены расширяться или сжиматься.
Это полезно для использования фиктивной кости с длиной `0` для сопоставления поз при перенацеливании между моделями с разным количеством костей.

## Константы и перечисления

<a id="entry-780f398d706780"></a>

### `TRANSFORM_FLAG_POSITION`

Значение `1` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет перенацелить позицию.

<a id="entry-3a8a6a89a140ba"></a>

### `TRANSFORM_FLAG_ROTATION`

Значение `2` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет перенацелить ротацию.

<a id="entry-ba659d1d34b26b"></a>

### `TRANSFORM_FLAG_SCALE`

Значение `4` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет перенаправить масштаб.

<a id="entry-6fc7f15d121af5"></a>

### `TRANSFORM_FLAG_ALL`

Значение `7` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет перенацелить положение/поворот/масштаб.

## Дополнительные методы в дампе Windows

<a id="entry-2251ba8a39a675"></a>

### `set_profile(profile: SkeletonProfile) → void`

[retarget_modifier_3d.cpp, строка 384](../source/scene/579287c1627111.html#f21)

Записывает значение свойства `profile`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a4c059c6ed4ce9"></a>

### `get_profile() → SkeletonProfile`

[retarget_modifier_3d.cpp, строка 391](../source/scene/579287c1627111.html#f22)

Возвращает значение свойства `profile`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f19e987c533bac"></a>

### `set_use_global_pose(use_global_pose: bool) → void`

[retarget_modifier_3d.cpp, строка 395](../source/scene/579287c1627111.html#f23)

Записывает значение свойства `use_global_pose`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a0277bc0d849c3"></a>

### `is_using_global_pose() → bool`

[retarget_modifier_3d.cpp, строка 406](../source/scene/579287c1627111.html#f24)

Возвращает значение свойства `use_global_pose`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a2d4963c296366"></a>

### `set_enable_flags(enable_flags: bitfield::RetargetModifier3D.TransformFlag) → void`

[retarget_modifier_3d.cpp, строка 410](../source/scene/579287c1627111.html#f25)

Записывает значение свойства `enable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a78165ee79781"></a>

### `get_enable_flags() → bitfield::RetargetModifier3D.TransformFlag`

[retarget_modifier_3d.cpp, строка 417](../source/scene/579287c1627111.html#f26)

Возвращает значение свойства `enable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/retarget_modifier_3d.cpp](../source/scene/579287c1627111.html)
- [scene/3d/retarget_modifier_3d.h](../source/scene/723942ee2a1fb3.html)
