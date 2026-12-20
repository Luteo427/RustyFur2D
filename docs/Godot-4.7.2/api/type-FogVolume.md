# FogVolume

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FogVolume.xml)

Регион, который вносит свой вклад в объемный туман по умолчанию из мировой среды.

[FogVolume](type-FogVolume.md) используются для добавления локализованного тумана в глобальный эффект объемного тумана. [FogVolume](type-FogVolume.md) также могут удалять объемный туман из определенных областей, если использовать [FogMaterial](type-FogMaterial.md) с отрицательным `FogMaterial.density`.
Производительность [FogVolume](type-FogVolume.md) напрямую связана с их относительным размером на экране и сложностью прикрепленного к ним [FogMaterial](type-FogMaterial.md). Лучше всего сохранять [FogVolume](type-FogVolume.md) относительно небольшими и простыми, где это возможно.
**Примечание:** [FogVolume](type-FogVolume.md) имеют видимый эффект, только если `Environment.volumetric_fog_enabled` равно `true`. Если вы не хотите, чтобы туман был виден глобально (но только в пределах узлов [FogVolume](type-FogVolume.md)), установите `Environment.volumetric_fog_density` на `0.0`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Volumetric fog and fog volumes](../manual/tutorials/3d/volumetric_fog.html)

## Свойства

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

[Material](type-Material.md), используемый [FogVolume](type-FogVolume.md). Может быть как встроенным [FogMaterial](type-FogMaterial.md), так и пользовательским [ShaderMaterial](type-ShaderMaterial.md).

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `int` · Запись `set_shape` · Чтение `get_shape` · Перечисление `RenderingServer.FogVolumeShape` · По умолчанию `3`

Форма [FogVolume](type-FogVolume.md). Может быть установлена как `RenderingServer.FOG_VOLUME_SHAPE_ELLIPSOID`, `RenderingServer.FOG_VOLUME_SHAPE_CONE`, `RenderingServer.FOG_VOLUME_SHAPE_CYLINDER`, `RenderingServer.FOG_VOLUME_SHAPE_BOX` или `RenderingServer.FOG_VOLUME_SHAPE_WORLD`.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(2, 2, 2)`

Размер [FogVolume](type-FogVolume.md), когда `shape` равен `RenderingServer.FOG_VOLUME_SHAPE_ELLIPSOID`, `RenderingServer.FOG_VOLUME_SHAPE_CONE`, `RenderingServer.FOG_VOLUME_SHAPE_CYLINDER` или `RenderingServer.FOG_VOLUME_SHAPE_BOX`.
**Примечание:** Тонкие объемы тумана могут мерцать при движении или вращении камеры. Это можно устранить, увеличив `ProjectSettings.rendering/environment/volumetric_fog/volume_depth` (за счет производительности) или уменьшив `Environment.volumetric_fog_length` (без потери производительности, но за счет более низкого диапазона тумана). В качестве альтернативы [FogVolume](type-FogVolume.md) можно сделать толще и использовать меньшую плотность в `material`.
**Примечание:** Если `shape` — `RenderingServer.FOG_VOLUME_SHAPE_CONE` или `RenderingServer.FOG_VOLUME_SHAPE_CYLINDER`, конус/цилиндр будет скорректирован в соответствии с размером. Неравномерное масштабирование форм конуса/цилиндра через свойство `size` не поддерживается, но вместо этого можно масштабировать узел [FogVolume](type-FogVolume.md).

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[fog_volume.cpp, строка 78](../source/scene/af21d96a9382c3.html#f4)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[fog_volume.cpp, строка 85](../source/scene/af21d96a9382c3.html#f5)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-487825b29b1eff"></a>

### `set_shape(shape: enum::RenderingServer.FogVolumeShape) → void`

[fog_volume.cpp, строка 89](../source/scene/af21d96a9382c3.html#f6)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2f29572730646"></a>

### `get_shape() → enum::RenderingServer.FogVolumeShape`

[fog_volume.cpp, строка 97](../source/scene/af21d96a9382c3.html#f7)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[fog_volume.cpp, строка 101](../source/scene/af21d96a9382c3.html#f8)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[fog_volume.cpp, строка 111](../source/scene/af21d96a9382c3.html#f9)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/fog_volume.cpp](../source/scene/af21d96a9382c3.html)
- [scene/3d/fog_volume.h](../source/scene/b31d981e31e6ba.html)
