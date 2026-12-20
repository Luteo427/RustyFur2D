# GPUParticlesCollisionBox3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesCollisionBox3D.xml)

Трехмерная форма столкновения частиц в форме коробки, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).

Форма столкновения частиц в форме коробки, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).
Формы столкновения частиц работают в реальном времени и могут перемещаться, вращаться и масштабироваться во время игры. В отличие от аттракторов, неравномерное масштабирование форм столкновения *не* поддерживается.
**Примечание:** `ParticleProcessMaterial.collision_mode` должен быть `ParticleProcessMaterial.COLLISION_RIGID` или `ParticleProcessMaterial.COLLISION_HIDE_ON_CONTACT` в материале процесса [GPUParticles3D](type-GPUParticles3D.md), чтобы столкновение работало.
**Примечание:** Столкновение частиц влияет только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(2, 2, 2)`

Размер области столкновения в трехмерных единицах.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[gpu_particles_collision_3d.cpp, строка 126](../source/scene/22bbc8c185a4f3.html#f14)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[gpu_particles_collision_3d.cpp, строка 132](../source/scene/22bbc8c185a4f3.html#f15)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
