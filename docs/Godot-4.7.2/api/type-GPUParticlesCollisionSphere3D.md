# GPUParticlesCollisionSphere3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesCollisionSphere3D.xml)

Сферическая трехмерная форма столкновения частиц, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).

Сферическая 3D-форма столкновения частиц, влияющая на узлы [GPUParticles3D](type-GPUParticles3D.md).
Формы столкновения частиц работают в реальном времени и могут перемещаться, вращаться и масштабироваться во время игры. В отличие от аттракторов, неравномерное масштабирование форм столкновения *не* поддерживается.
**Примечание:** `ParticleProcessMaterial.collision_mode` должен быть `ParticleProcessMaterial.COLLISION_RIGID` или `ParticleProcessMaterial.COLLISION_HIDE_ON_CONTACT` в материале процесса [GPUParticles3D](type-GPUParticles3D.md), чтобы столкновение работало.
**Примечание:** Столкновение частиц влияет только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `1.0`

Радиус сферы столкновения в трехмерных единицах.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[gpu_particles_collision_3d.cpp, строка 78](../source/scene/22bbc8c185a4f3.html#f6)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[gpu_particles_collision_3d.cpp, строка 84](../source/scene/22bbc8c185a4f3.html#f7)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
