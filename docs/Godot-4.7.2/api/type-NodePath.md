# NodePath

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NodePath.xml)

Предварительно проанализированный путь дерева сцены.

Встроенный тип [Variant](type-Variant.md) [NodePath](type-NodePath.md) представляет собой путь к узлу или свойству в иерархии узлов. Он разработан для эффективной передачи во многие встроенные методы (такие как `Node.get_node`, `Object.set_indexed`, `Tween.tween_property` и т. д.) без жесткой зависимости от узла или свойства, на которые они указывают.
Путь к узлу представлен как [String](type-String.md), состоящий из разделенных косой чертой (`/`) имен узлов и разделенных двоеточием (`:`) имен свойств (также называемых «подименами»). Подобно пути файловой системы, `".."` и `"."` являются специальными именами узлов. Они ссылаются на родительский узел и текущий узел соответственно.
Следующие примеры являются путями относительно текущего узла:


```
^"A"     # Указывает на прямого потомка А.
^"A/B"   # Указывает на дочерний элемент А — B.
^"."     # Указывает на текущий узел.
^".."    # Указывает на родительский узел.
^"../C"  # Указывает на родственный узел C.
^"../.." # Указывает на прародительский узел.
```


Начальная косая черта означает, что путь абсолютный и начинается с [SceneTree](type-SceneTree.md):


```
^"/root"            # Указывает на корневое окно SceneTree.
^"/root/Title"      # Может указывать на корневой узел основной сцены с именем «Title».
^"/root/Global"     # Может указывать на автоматически загруженный узел или сцену с именем «Global».
```


Несмотря на свое название, пути узлов также могут указывать на свойство:


```
^":position"           # Указывает на положение этого объекта.
^":position:x"         # Указывает на положение данного объекта по оси x.
^"Camera3D:rotation:y" # Указывает на дочернюю камеру Camera3D и ее вращение по оси Y.
^"/root:size:x"        # Указывает на корневое окно и его ширину.
```


В некоторых ситуациях можно опустить ведущий `:` при указании на свойство объекта. Например, это касается `Object.set_indexed` и `Tween.tween_property`, поскольку эти методы вызывают `NodePath.get_as_property_path` под капотом. Однако обычно рекомендуется сохранять префикс `:`.
Пути узлов не могут проверять, являются ли они допустимыми, и могут указывать на узлы или свойства, которые не существуют. Их значение полностью зависит от контекста, в котором они используются.
Обычно вам не нужно беспокоиться о типе [NodePath](type-NodePath.md), поскольку строки автоматически преобразуются в этот тип при необходимости. Бывают случаи, когда определение путей узлов полезно. Например, экспортированные свойства [NodePath](type-NodePath.md) позволяют вам легко выбирать любой узел в текущей редактируемой сцене. Они также автоматически обновляются при перемещении, переименовании или удалении узлов в редакторе дерева сцены. См. также `@GDScript.@export_node_path`.
См. также [StringName](type-StringName.md), который является похожим типом, разработанным для оптимизированных строк.
**Примечание:** В булевом контексте [NodePath](type-NodePath.md) будет оцениваться как `false`, если он пуст (`NodePath("")`). В противном случае [NodePath](type-NodePath.md) всегда будет оцениваться как `true`.

## Руководства

- [2D Role Playing Game (RPG) Demo](https://godotengine.org/asset-library/asset/2729)

## Методы

<a id="entry-3dc2ca9ac4b2fa"></a>

### `get_as_property_path() → NodePath`

[node_path.cpp, строка 310](../source/core/909652674c0a41.html#f22)

Модификаторы `const`

Возвращает копию этого пути узла с префиксом двоеточия (`:`), преобразуя его в чистый путь свойства без имен узлов (относительно текущего узла).



```gdscript
# node_path указывает на свойство «x» дочернего узла с именем «position».
var node_path = ^"position:x"

# property_path указывает на «position» по оси «x» этого узла.
var property_path = node_path.get_as_property_path()
print(property_path) # Выводит ":position:x"
```




```csharp
// node_path указывает на свойство «x» дочернего узла с именем «position».
var nodePath = new NodePath("position:x");

// property_path указывает на «position» по оси «x» этого узла.
NodePath propertyPath = nodePath.GetAsPropertyPath();
GD.Print(propertyPath); // Выводит ":position:x"
```

<a id="entry-e666e17dd4314f"></a>

### `get_concatenated_names() → StringName`

[node_path.cpp, строка 204](../source/core/909652674c0a41.html#f18)

Модификаторы `const`

Возвращает все имена узлов, объединенные с помощью символа косой черты (`/`) как единое [StringName](type-StringName.md).

<a id="entry-6c5022a7b0be33"></a>

### `get_concatenated_subnames() → StringName`

[node_path.cpp, строка 222](../source/core/909652674c0a41.html#f19)

Модификаторы `const`

Возвращает все подимена свойств, объединенные символом двоеточия (`:`) как единое [StringName](type-StringName.md).



```gdscript
var node_path = ^"Sprite2D:texture:resource_name"
print(node_path.get_concatenated_subnames()) # Выводит "texture:resource_name"
```




```csharp
var nodePath = new NodePath("Sprite2D:texture:resource_name");
GD.Print(nodePath.GetConcatenatedSubnames()); // Выводит "texture:resource_name"
```

<a id="entry-44238d40eb9d44"></a>

### `get_name(idx: int) → StringName`

[node_path.cpp, строка 67](../source/core/909652674c0a41.html#f4)

Модификаторы `const`

Возвращает имя узла, указанное `idx`, начиная с 0. Если `idx` выходит за пределы, генерируется ошибка. См. также `get_subname_count` и `get_name_count`.



```gdscript
var sprite_path = NodePath("../RigidBody2D/Sprite2D")
print(sprite_path.get_name(0)) # Выводит ".."
print(sprite_path.get_name(1)) # Выводит "RigidBody2D"
print(sprite_path.get_name(2)) # Выводит "Sprite"
```




```csharp
var spritePath = new NodePath("../RigidBody2D/Sprite2D");
GD.Print(spritePath.GetName(0)); // Выводит ".."
GD.Print(spritePath.GetName(1)); // Выводит "PathFollow2D"
GD.Print(spritePath.GetName(2)); // Выводит "Sprite"
```

<a id="entry-762f902fa8c89a"></a>

### `get_name_count() → int`

[node_path.cpp, строка 59](../source/core/909652674c0a41.html#f3)

Модификаторы `const`

Возвращает количество имен узлов в пути. Подимена свойств не включены.
Например, `"../RigidBody2D/Sprite2D:texture"` содержит 3 имени узлов.

<a id="entry-1aecca6bad610c"></a>

### `get_subname(idx: int) → StringName`

[node_path.cpp, строка 81](../source/core/909652674c0a41.html#f6)

Модификаторы `const`

Возвращает имя свойства, указанное `idx`, начиная с 0. Если `idx` выходит за пределы, генерируется ошибка. См. также `get_subname_count`.



```gdscript
var path_to_name = NodePath("Sprite2D:texture:resource_name")
print(path_to_name.get_subname(0)) # Выводит "texture"
print(path_to_name.get_subname(1)) # Выводит "resource_name"
```




```csharp
var pathToName = new NodePath("Sprite2D:texture:resource_name");
GD.Print(pathToName.GetSubname(0)); // Выводит "texture"
GD.Print(pathToName.GetSubname(1)); // Выводит "resource_name"
```

<a id="entry-fe92ef825221dc"></a>

### `get_subname_count() → int`

[node_path.cpp, строка 73](../source/core/909652674c0a41.html#f5)

Модификаторы `const`

Возвращает количество имен свойств («подимен») в пути. Каждое подимя в пути узла указывается после символа двоеточия (`:`).
Например, `"Level/RigidBody2D/Sprite2D:texture:resource_name"` содержит 2 подимени.

<a id="entry-f153d0206a7651"></a>

### `hash() → int`

[node_path.h, строка 73](../source/core/e5a3de4109f45d.html#f0)

Модификаторы `const`

Возвращает 32-битное хэш-значение, представляющее содержимое пути узла.
**Примечание:** Пути узлов с одинаковыми значениями хэша *не* гарантированно будут одинаковыми из-за коллизий хэшей. Пути узлов с разными значениями хэшей гарантированно будут разными.

<a id="entry-0d335e4ff8b4f5"></a>

### `is_absolute() → bool`

[node_path.cpp, строка 51](../source/core/909652674c0a41.html#f2)

Модификаторы `const`

Возвращает `true`, если путь к узлу абсолютный. В отличие от относительного пути, абсолютный путь представлен начальным символом косой черты (`/`) и всегда начинается с [SceneTree](type-SceneTree.md). Его можно использовать для надежного доступа к узлам из корневого узла (например, `"/root/Global"`, если существует автозагрузка с именем "Global").

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[node_path.cpp, строка 327](../source/core/909652674c0a41.html#f23)

Модификаторы `const`

Возвращает `true`, если путь к узлу был создан из пустой [String](type-String.md) (`""`).

<a id="entry-b4cbf3183fb91f"></a>

### `slice(begin: int, end: int = 2147483647) → NodePath`

[node_path.cpp, строка 240](../source/core/909652674c0a41.html#f20)

Модификаторы `const`

Возвращает срез [NodePath](type-NodePath.md) от `begin` (включительно) до `end` (исключительно) как новый [NodePath](type-NodePath.md).
Абсолютное значение `begin` и `end` будет ограничено суммой `get_name_count` и `get_subname_count`, поэтому значение по умолчанию для `end` делает его срезом до конца [NodePath](type-NodePath.md) по умолчанию (т. е. `path.slice(1)` является сокращением для `path.slice(1, path.get_name_count() + path.get_subname_count())`).
Если `begin` или `end` отрицательны, они будут относительными к концу [NodePath](type-NodePath.md) (т. е. `path.slice(0, -2)` является сокращением для `path.slice(0, path.get_name_count() + path.get_subname_count() - 2)`).

## Конструкторы

<a id="entry-13c86ac26043ee"></a>

### `NodePath() → NodePath`

[node_path.cpp, строка 363](../source/core/909652674c0a41.html#f26) · [node_path.cpp, строка 375](../source/core/909652674c0a41.html#f27) · [node_path.cpp, строка 388](../source/core/909652674c0a41.html#f28) · [node_path.cpp, строка 394](../source/core/909652674c0a41.html#f29) · [node_path.h, строка 97](../source/core/e5a3de4109f45d.html#f1) · [NodePath.cs, строка 76](../source/modules/cca3e474042dfe.html#f3) · [NodePath.cs, строка 89](../source/modules/cca3e474042dfe.html#f4) · [NodePath.cs, строка 122](../source/modules/cca3e474042dfe.html#f5)

Создает пустой [NodePath](type-NodePath.md).

<a id="entry-bc13792506f388"></a>

### `NodePath(from: NodePath) → NodePath`

[node_path.cpp, строка 363](../source/core/909652674c0a41.html#f26) · [node_path.cpp, строка 375](../source/core/909652674c0a41.html#f27) · [node_path.cpp, строка 388](../source/core/909652674c0a41.html#f28) · [node_path.cpp, строка 394](../source/core/909652674c0a41.html#f29) · [node_path.h, строка 97](../source/core/e5a3de4109f45d.html#f1) · [NodePath.cs, строка 76](../source/modules/cca3e474042dfe.html#f3) · [NodePath.cs, строка 89](../source/modules/cca3e474042dfe.html#f4) · [NodePath.cs, строка 122](../source/modules/cca3e474042dfe.html#f5)

Создает [NodePath](type-NodePath.md) как копию заданного [NodePath](type-NodePath.md).

<a id="entry-a3c8933114a911"></a>

### `NodePath(from: String) → NodePath`

[node_path.cpp, строка 363](../source/core/909652674c0a41.html#f26) · [node_path.cpp, строка 375](../source/core/909652674c0a41.html#f27) · [node_path.cpp, строка 388](../source/core/909652674c0a41.html#f28) · [node_path.cpp, строка 394](../source/core/909652674c0a41.html#f29) · [node_path.h, строка 97](../source/core/e5a3de4109f45d.html#f1) · [NodePath.cs, строка 76](../source/modules/cca3e474042dfe.html#f3) · [NodePath.cs, строка 89](../source/modules/cca3e474042dfe.html#f4) · [NodePath.cs, строка 122](../source/modules/cca3e474042dfe.html#f5)

Создает [NodePath](type-NodePath.md) из [String](type-String.md). Созданный путь является абсолютным, если предваряется косой чертой (см. `is_absolute`).
"Подимена", необязательно включаемые после пути к целевому узлу, могут указывать на свойства, а также могут быть вложенными.
Следующие строки могут быть допустимыми путями узлов:


```
# Указывает на узел Sprite2D.
"Level/RigidBody2D/Sprite2D"

# Указывает на узел Sprite2D и его ресурс «texture».
# get_node() извлечет Sprite2D, в то время как get_node_and_resource()
# извлечет как узел Sprite2D, так и ресурс «texture».
"Level/RigidBody2D/Sprite2D:texture"

# Указывает на узел Sprite2D и его свойство «position».
"Level/RigidBody2D/Sprite2D:position"

# Указывает на узел Sprite2D и компонент «x» его свойства «position».
"Level/RigidBody2D/Sprite2D:position:x"

# Указывает на узел RigidBody2D как на абсолютный путь, начинающийся от SceneTree.
"/root/Level/RigidBody2D"
```


**Примечание:** В GDScript также можно преобразовать постоянную строку в путь к узлу, добавив к ней префикс `^`. `^"path/to/node"` эквивалентно `NodePath("path/to/node")`.

## Операторы

<a id="entry-018ee6f5ebb259"></a>

### `operator !=(right: NodePath) → bool`

Возвращает `true`, если пути двух узлов не равны.

<a id="entry-07ce96f2acdd23"></a>

### `operator ==(right: NodePath) → bool`

Возвращает `true`, если два пути узлов равны, то есть они состоят из одинаковых имен узлов и подимен в одинаковом порядке.

## Реализация в исходниках

- [core/string/node_path.cpp](../source/core/909652674c0a41.html)
- [core/string/node_path.h](../source/core/e5a3de4109f45d.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · да. Доступ по ключу · нет.

- `NodePath == Variant → bool`
- `NodePath != Variant → bool`
- `NodePath not  → bool`
- `NodePath == NodePath → bool`
- `NodePath != NodePath → bool`
- `NodePath in Dictionary → bool`
- `NodePath in Array → bool`
- Конструктор ABI №0 · `NodePath()`
- Конструктор ABI №1 · `NodePath(from: NodePath)`
- Конструктор ABI №2 · `NodePath(from: String)`
