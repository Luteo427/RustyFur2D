# InstancePlaceholder

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InstancePlaceholder.xml)

Заполнитель для корневого [Node](type-Node.md) [PackedScene](type-PackedScene.md).

Включение параметра **Загрузить как плейсхолдер** для созданной сцены в редакторе приводит к её замене на [InstancePlaceholder](type-InstancePlaceholder.md) при запуске игры, но не заменяет узел в редакторе. Это позволяет отложить фактическую загрузку сцены до вызова `create_instance`. Это полезно, чтобы избежать одновременной загрузки больших сцен, загружая их по частям.
**Примечание:** Как и [Node](type-Node.md), [InstancePlaceholder](type-InstancePlaceholder.md) не имеет преобразования. Это приводит к тому, что все дочерние узлы располагаются относительно начала координат [Viewport](type-Viewport.md), а не относительно их родительских узлов, как отображается в редакторе. Замена плейсхолдера на сцену с преобразованием снова преобразует дочерние узлы относительно их родительских узлов.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-ea70641aef1303"></a>

### `create_instance(replace: bool = false, custom_scene: PackedScene = null) → Node`

[instance_placeholder.cpp, строка 74](../source/scene/51658e0d7af8ac.html#f5)

Вызовите этот метод для фактической загрузки узла. Созданный узел будет помещен как родственный *выше* [InstancePlaceholder](type-InstancePlaceholder.md) в дереве сцены. Ссылка на [Node](type-Node.md) также возвращается для удобства.
**Примечание:** `create_instance` не является потокобезопасным. Используйте `Object.call_deferred` при вызове из потока.

<a id="entry-c2a8f6082e0be3"></a>

### `get_instance_path() → String`

[instance_placeholder.cpp, строка 70](../source/scene/51658e0d7af8ac.html#f4)

Модификаторы `const`

Получает путь к файлу ресурсов [PackedScene](type-PackedScene.md), который загружается по умолчанию при вызове `create_instance`. Не потоко-безопасно. Используйте `Object.call_deferred` при вызове из потока.

<a id="entry-d0ad95c4190e1b"></a>

### `get_stored_values(with_order: bool = false) → Dictionary`

[instance_placeholder.cpp, строка 233](../source/scene/51658e0d7af8ac.html#f8)

Возвращает список свойств, которые будут применены к узлу при вызове `create_instance`. 
Если `with_order` равен `true`, ключ с именем `.order` (обратите внимание на начальную точку) добавляется в словарь. Этот ключ `.order` представляет собой [Array](type-Array.md) имен свойств [String](type-String.md), определяющих порядок, в котором будут применены свойства (индекс 0 является первым).

## Реализация в исходниках

- [scene/main/instance_placeholder.cpp](../source/scene/51658e0d7af8ac.html)
