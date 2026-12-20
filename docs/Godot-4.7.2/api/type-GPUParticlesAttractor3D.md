# GPUParticlesAttractor3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesAttractor3D.xml)

Абстрактный базовый класс для аттракторов трехмерных частиц.

Аттракторы частиц можно использовать для притяжения частиц к началу аттрактора или для их отталкивания от начала аттрактора.
Аттракторы частиц работают в реальном времени и могут перемещаться, вращаться и масштабироваться во время игры. В отличие от форм столкновений, также поддерживается неравномерное масштабирование аттракторов.
Аттракторы можно временно отключить, скрыв их или установив их `strength` на `0.0`.
**Примечание:** Аттракторы частиц влияют только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).

core · Создание экземпляра через ClassDB отключено

## Свойства

<a id="entry-517297be1b7a34"></a>

### `attenuation`

Тип `float` · Запись `set_attenuation` · Чтение `get_attenuation` · По умолчанию `1.0`

Затухание аттрактора частиц. Более высокие значения приводят к более плавному отталкиванию частиц по мере их приближения к началу координат аттрактора. Нулевые или отрицательные значения приведут к тому, что частицы будут отталкиваться очень быстро, как только коснутся краев аттрактора.

<a id="entry-aab728b40d7920"></a>

### `cull_mask`

Тип `int` · Запись `set_cull_mask` · Чтение `get_cull_mask` · По умолчанию `4294967295`

Слои рендеринга частиц (`VisualInstance3D.layers`), на которые будет влиять аттрактор. По умолчанию все частицы подвержены влиянию аттрактора.
После соответствующей настройки узлов частиц можно снять отметку с определенных слоев, чтобы предотвратить влияние аттракторов на определенные частицы. Например, это можно использовать, если вы используете аттрактор как часть эффекта заклинания, но не хотите, чтобы аттрактор влиял на несвязанные погодные частицы в той же позиции.
Притяжение частиц также можно отключить на основе материала процесса, установив `ParticleProcessMaterial.attractor_interaction_enabled` на узле [GPUParticles3D](type-GPUParticles3D.md).

<a id="entry-3c85a3760fd1ce"></a>

### `directionality`

Тип `float` · Запись `set_directionality` · Чтение `get_directionality` · По умолчанию `0.0`

Регулирует направленность аттрактора. При `0.0` аттрактор вообще не направлен: он будет притягивать частицы к своему центру. При `1.0` аттрактор полностью направлен: частицы всегда будут подталкиваться к локальному -Z (или +Z, если `strength` отрицательна).
**Примечание:** Если `directionality` больше `0.0`, направление, в котором подталкиваются частицы, можно изменить, вращая узел [GPUParticlesAttractor3D](type-GPUParticlesAttractor3D.md).

<a id="entry-76beacb696e65b"></a>

### `strength`

Тип `float` · Запись `set_strength` · Чтение `get_strength` · По умолчанию `1.0`

Регулирует силу аттрактора. Если `strength` отрицательна, частицы будут отталкиваться в противоположном направлении. Частицы будут отталкиваться *от* начала аттрактора, если `directionality` равен `0.0`, или к локальному +Z, если `directionality` больше `0.0`.

## Дополнительные методы в дампе Windows

<a id="entry-35b0e2c075fce6"></a>

### `set_cull_mask(mask: int) → void`

[gpu_particles_collision_3d.cpp, строка 854](../source/scene/22bbc8c185a4f3.html#f65)

Записывает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6953e01013d012"></a>

### `get_cull_mask() → int`

[gpu_particles_collision_3d.cpp, строка 859](../source/scene/22bbc8c185a4f3.html#f66)

Возвращает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98d568777dd846"></a>

### `set_strength(strength: float) → void`

[gpu_particles_collision_3d.cpp, строка 863](../source/scene/22bbc8c185a4f3.html#f67)

Записывает значение свойства `strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47dbafe4245477"></a>

### `get_strength() → float`

[gpu_particles_collision_3d.cpp, строка 868](../source/scene/22bbc8c185a4f3.html#f68)

Возвращает значение свойства `strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1597c5226ac9a"></a>

### `set_attenuation(attenuation: float) → void`

[gpu_particles_collision_3d.cpp, строка 872](../source/scene/22bbc8c185a4f3.html#f69)

Записывает значение свойства `attenuation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a0167a4fe9f451"></a>

### `get_attenuation() → float`

[gpu_particles_collision_3d.cpp, строка 877](../source/scene/22bbc8c185a4f3.html#f70)

Возвращает значение свойства `attenuation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9f8406cc1f882f"></a>

### `set_directionality(amount: float) → void`

[gpu_particles_collision_3d.cpp, строка 881](../source/scene/22bbc8c185a4f3.html#f71)

Записывает значение свойства `directionality`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a08f30fca0857f"></a>

### `get_directionality() → float`

[gpu_particles_collision_3d.cpp, строка 887](../source/scene/22bbc8c185a4f3.html#f72)

Возвращает значение свойства `directionality`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
- [scene/3d/gpu_particles_collision_3d.h](../source/scene/17cb44a58aab00.html)
