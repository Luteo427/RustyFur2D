# GPUParticlesAttractorVectorField3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GPUParticlesAttractor3D](type-GPUParticlesAttractor3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GPUParticlesAttractorVectorField3D.xml)

Коробчатый аттрактор с различными направлениями и силами, определенными в нем, который влияет на частицы из узлов [GPUParticles3D](type-GPUParticles3D.md).

Коробчатый аттрактор с различными направлениями и силами, определенными в нем, который влияет на частицы из узлов [GPUParticles3D](type-GPUParticles3D.md).
В отличие от [GPUParticlesAttractorBox3D](type-GPUParticlesAttractorBox3D.md), [GPUParticlesAttractorVectorField3D](type-GPUParticlesAttractorVectorField3D.md) использует `texture` для влияния на силу притяжения внутри коробки. Это можно использовать для создания сложных сценариев притяжения, в которых частицы движутся в разных направлениях в зависимости от их местоположения. Это может быть полезно для погодных эффектов, таких как песчаные бури.
Аттракторы частиц работают в реальном времени и могут перемещаться, вращаться и масштабироваться во время игры. В отличие от форм столкновений, также поддерживается неравномерное масштабирование аттракторов.
**Примечание:** Аттракторы частиц влияют только на [GPUParticles3D](type-GPUParticles3D.md), а не на [CPUParticles3D](type-CPUParticles3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(2, 2, 2)`

Размер поля векторного поля в трехмерных единицах.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture3D` · Запись `set_texture` · Чтение `get_texture`

Трехмерная текстура, которая будет использоваться. Значения линейно интерполируются между пикселями текстуры.
**Примечание:** Для повышения производительности разрешение трехмерной текстуры должно отражать `size` аттрактора. Поскольку притяжение частиц обычно представляет собой низкочастотные данные, текстуру можно поддерживать в низком разрешении, например 64×64×64.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[gpu_particles_collision_3d.cpp, строка 1029](../source/scene/22bbc8c185a4f3.html#f93)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[gpu_particles_collision_3d.cpp, строка 1035](../source/scene/22bbc8c185a4f3.html#f94)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0a329fef099bf1"></a>

### `set_texture(texture: Texture3D) → void`

[gpu_particles_collision_3d.cpp, строка 1039](../source/scene/22bbc8c185a4f3.html#f95)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2163b6f85cd157"></a>

### `get_texture() → Texture3D`

[gpu_particles_collision_3d.cpp, строка 1045](../source/scene/22bbc8c185a4f3.html#f96)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/gpu_particles_collision_3d.cpp](../source/scene/22bbc8c185a4f3.html)
