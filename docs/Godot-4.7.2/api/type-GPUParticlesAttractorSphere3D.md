# GPUParticlesAttractorSphere3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GPUParticlesAttractor3D](type-GPUParticlesAttractor3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesAttractorSphere3D.xml)

Аттрактор в форме сфероида, влияющий на частицы из узлов [GPUParticles3D](type-GPUParticles3D.md).

Сфероидальный аттрактор, который влияет на частицы из узлов [GPUParticles3D](type-GPUParticles3D.md). Может использоваться для притяжения частиц к своему источнику или для их отталкивания от своего источника.
Аттракторы частиц работают в реальном времени и могут перемещаться, вращаться и масштабироваться во время игры. В отличие от форм столкновений, также поддерживается неравномерное масштабирование аттракторов.
**Примечание:** Аттракторы частиц влияют только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `1.0`

Радиус сферы притяжения в трехмерных единицах.
**Примечание:** Растянутые эллипсы можно получить, используя неравномерное масштабирование на узле [GPUParticlesAttractorSphere3D](type-GPUParticlesAttractorSphere3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[gpu_particles_collision_3d.cpp, строка 929](../source/scene/22bbc8c185a4f3.html#f77)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[gpu_particles_collision_3d.cpp, строка 935](../source/scene/22bbc8c185a4f3.html#f78)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
