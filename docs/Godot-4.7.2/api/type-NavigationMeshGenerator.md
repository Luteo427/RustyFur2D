# NavigationMeshGenerator

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationMeshGenerator.xml)

Вспомогательный класс для создания и очистки навигационных сеток.

Этот класс отвечает за создание и очистку навигационных сеток 3D, используемых в качестве ресурсов [NavigationMesh](type-NavigationMesh.md) внутри [NavigationRegion3D](type-NavigationRegion3D.md). [NavigationMeshGenerator](type-NavigationMeshGenerator.md) имеет очень ограниченное или вообще не используется для 2D, поскольку процесс запекания навигационной сетки ожидает анализа типов узлов 3D и исходной геометрии 3D.
Запекание всей навигационной сетки лучше всего выполнять в отдельном потоке, поскольку вокселизация, тесты столкновений и этапы оптимизации сетки являются очень медленными и ресурсоемкими операциями.
Запекание навигационной сетки происходит в несколько этапов, и результат зависит от исходной 3D-геометрии и свойств ресурса [NavigationMesh](type-NavigationMesh.md). На первом этапе, начиная с корневого узла и в зависимости от свойств [NavigationMesh](type-NavigationMesh.md), все допустимые исходные 3D-узлы геометрии собираются из [SceneTree](type-SceneTree.md). Во-вторых, все собранные узлы анализируются на предмет соответствующих данных 3D-геометрии, и создается объединенная 3D-сетка. Из-за множества различных типов анализируемых объектов, от обычных [MeshInstance3D](type-MeshInstance3D.md)-ов до [CSGShape3D](type-CSGShape3D.md)-ов или различных [CollisionObject3D](type-CollisionObject3D.md)-ов, некоторые операции по сбору данных геометрии могут вызывать синхронизации [RenderingServer](type-RenderingServer.md) и [PhysicsServer3D](type-PhysicsServer3D.md). Синхронизация сервера может иметь отрицательное влияние на время выпечки или частоту кадров, поскольку она часто включает блокировку [Mutex](type-Mutex.md) для безопасности потока. Множество анализируемых объектов и непрерывная синхронизация с другими потоковыми серверами могут значительно увеличить время выпечки. С другой стороны, лишь немногим, но очень большим и сложным объектам потребуется некоторое время для подготовки к отправке на серверы, что может заметно замедлить рендеринг следующего кадра. Как правило, общее количество анализируемых объектов, их индивидуальный размер и сложность должны быть сбалансированы, чтобы избежать проблем с частотой кадров или слишком длительного времени запекания. Затем объединенная сетка передается в объект Recast Navigation для проверки исходной геометрии на предмет пригодности для проходимости, соответствующей свойствам агента [NavigationMesh](type-NavigationMesh.md), путем создания воксельного мира вокруг ограничивающей области сетки.
Затем финализированная навигационная сетка возвращается и сохраняется внутри [NavigationMesh](type-NavigationMesh.md) для использования в качестве ресурса внутри узлов [NavigationRegion3D](type-NavigationRegion3D.md).
**Примечание:** Использование сеток не только для определения проходимых поверхностей, но и для запекания препятствий навигации не всегда работает. Запекание навигации не имеет понятия о том, что такое геометрия «внутри» при работе с исходной геометрией сетки, и это сделано намеренно. В зависимости от текущих параметров запекания, как только мешающая сетка становится достаточно большой, чтобы вместить область навигационной сетки внутри, запекание сгенерирует области навигационной сетки, которые находятся внутри мешающей исходной геометрии сетки.

**deprecated** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using NavigationMeshes](../manual/tutorials/navigation/navigation_using_navigationmeshes.html)

## Методы

<a id="entry-717ea7f9c69bc2"></a>

### `bake(navigation_mesh: NavigationMesh, root_node: Node) → void`

[navigation_mesh_generator.cpp, строка 51](../source/modules/39d3d571a52481.html#f3)

Запекает `navigation_mesh` с исходной геометрией, собранной, начиная с `root_node`.

**deprecated** Этот метод устарел из-за изменений в потоке ядра. Чтобы обновить существующий код, сначала создайте ресурс [NavigationMeshSourceGeometryData3D](type-NavigationMeshSourceGeometryData3D.md). Используйте этот ресурс с `parse_source_geometry_data` для анализа [SceneTree](type-SceneTree.md) на предмет узлов, которые должны способствовать запеканию навигационной сетки. Анализ [SceneTree](type-SceneTree.md) должен выполняться в основном потоке. После завершения анализа используйте ресурс с `bake_from_source_geometry_data` для запекания навигационной сетки.

<a id="entry-8768758242f4cc"></a>

### `bake_from_source_geometry_data(navigation_mesh: NavigationMesh, source_geometry_data: NavigationMeshSourceGeometryData3D, callback: Callable = Callable()) → void`

[navigation_mesh_generator.cpp, строка 66](../source/modules/39d3d571a52481.html#f6)

Запекает предоставленный `navigation_mesh` с данными из предоставленного `source_geometry_data`. После завершения процесса будет вызван необязательный `callback`.

<a id="entry-15599c2b96c5d3"></a>

### `clear(navigation_mesh: NavigationMesh) → void`

[navigation_mesh_generator.cpp, строка 55](../source/modules/39d3d571a52481.html#f4)

Удаляет все полигоны и вершины из предоставленного ресурса `navigation_mesh`.

<a id="entry-548bf69282dfff"></a>

### `parse_source_geometry_data(navigation_mesh: NavigationMesh, source_geometry_data: NavigationMeshSourceGeometryData3D, root_node: Node, callback: Callable = Callable()) → void`

[navigation_mesh_generator.cpp, строка 62](../source/modules/39d3d571a52481.html#f5)

Анализирует [SceneTree](type-SceneTree.md) на предмет исходной геометрии в соответствии со свойствами `navigation_mesh`. Обновляет предоставленный ресурс `source_geometry_data` полученными данными. Затем ресурс можно использовать для запекания навигационной сетки с помощью `bake_from_source_geometry_data`. После завершения процесса будет вызван необязательный `callback`.
**Примечание:** Эта функция должна выполняться в основном потоке или с отложенным вызовом, поскольку SceneTree не является потокобезопасным.
**Производительность:** Несмотря на удобство, чтение массивов данных из ресурсов [Mesh](type-Mesh.md) может отрицательно повлиять на частоту кадров. Данные должны быть получены от графического процессора, останавливая [RenderingServer](type-RenderingServer.md) в процессе. Для производительности предпочтительнее использовать, например, формы столкновений или создавать массивы данных полностью в коде.

## Реализация в исходниках

- [modules/navigation_3d/3d/navigation_mesh_generator.cpp](../source/modules/39d3d571a52481.html)
