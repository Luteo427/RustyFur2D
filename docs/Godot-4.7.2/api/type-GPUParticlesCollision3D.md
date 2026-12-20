# GPUParticlesCollision3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesCollision3D.xml)

Абстрактный базовый класс для трехмерных форм столкновений частиц, влияющих на узлы [GPUParticles3D](type-GPUParticles3D.md).

Формы столкновений частиц можно использовать для остановки или отскока частиц от них.
Формы столкновений частиц работают в реальном времени и могут перемещаться, вращаться и масштабироваться во время игры. В отличие от аттракторов, неравномерное масштабирование форм столкновений *не* поддерживается.
Формы столкновений частиц можно временно отключить, скрыв их.
**Примечание:** `ParticleProcessMaterial.collision_mode` должен быть `ParticleProcessMaterial.COLLISION_RIGID` или `ParticleProcessMaterial.COLLISION_HIDE_ON_CONTACT` в материале процесса [GPUParticles3D](type-GPUParticles3D.md), чтобы столкновение работало.
**Примечание:** Столкновение частиц влияет только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).
**Примечание:** Частицы, выталкиваемые движущимся коллайдером, не будут интерполироваться, что может привести к видимым заиканиям. Это можно устранить, установив `GPUParticles3D.fixed_fps` на `0` или значение, которое соответствует или превышает целевую частоту кадров.

core · Создание экземпляра через ClassDB отключено

## Свойства

<a id="entry-aab728b40d7920"></a>

### `cull_mask`

Тип `int` · Запись `set_cull_mask` · Чтение `get_cull_mask` · По умолчанию `4294967295`

Слои рендеринга частиц (`VisualInstance3D.layers`), на которые будет влиять форма столкновения. По умолчанию все частицы, у которых `ParticleProcessMaterial.collision_mode` установлен на `ParticleProcessMaterial.COLLISION_RIGID` или `ParticleProcessMaterial.COLLISION_HIDE_ON_CONTACT`, будут затронуты формой столкновения.
После соответствующей настройки узлов частиц можно снять отметку с определенных слоев, чтобы предотвратить воздействие коллайдеров на определенные частицы. Например, это можно использовать, если вы используете коллайдер как часть эффекта заклинания, но не хотите, чтобы коллайдер влиял на несвязанные погодные частицы в той же позиции.
Столкновение частиц также можно отключить на основе материала для каждого процесса, установив `ParticleProcessMaterial.collision_mode` на узле [GPUParticles3D](type-GPUParticles3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-35b0e2c075fce6"></a>

### `set_cull_mask(mask: int) → void`

[gpu_particles_collision_3d.cpp, строка 42](../source/scene/22bbc8c185a4f3.html#f0)

Записывает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6953e01013d012"></a>

### `get_cull_mask() → int`

[gpu_particles_collision_3d.cpp, строка 47](../source/scene/22bbc8c185a4f3.html#f1)

Возвращает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
- [scene/3d/gpu_particles_collision_3d.h](../source/scene/17cb44a58aab00.html)
