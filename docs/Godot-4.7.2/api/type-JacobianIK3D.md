# JacobianIK3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [IterateIK3D](type-IterateIK3D.md) → [ChainIK3D](type-ChainIK3D.md) → [IKModifier3D](type-IKModifier3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/JacobianIK3D.xml)

Решатель обратной кинематики на основе транспонирования матрицы Якоби.

[JacobianIK3D](type-JacobianIK3D.md) вычисляет вращения для всех суставов одновременно, обеспечивая естественное и плавное движение. Он особенно подходит для биологической анимации.
Результирующее скручивание вокруг вектора движения всегда будет сохраняться из предыдущей позы.
**Примечание:** Он сходится медленнее, чем другие решатели обратной кинематики, что приводит к более плавному и менее быстрому отслеживанию целей.

core · Создание экземпляра через ClassDB доступно

## Реализация в исходниках

- [scene/3d/jacobian_ik_3d.cpp](../source/scene/e7949a2b793f8e.html)
