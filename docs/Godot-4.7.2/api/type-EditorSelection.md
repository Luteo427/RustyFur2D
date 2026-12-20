# EditorSelection

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorSelection.xml)

Управляет выбором SceneTree в редакторе.

Этот объект управляет выбором SceneTree в редакторе.
**Примечание:** Этот класс не следует создавать напрямую. Вместо этого получите доступ к синглтону с помощью `EditorInterface.get_selection`.

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-244504ef64da34"></a>

### `add_node(node: Node) → void`

[editor_data.cpp, строка 1283](../source/editor/f0240d0efbe692.html#f107)

Добавляет узел к выделению.
**Примечание:** Новый выбранный узел не будет автоматически отредактирован в инспекторе. Если вы хотите отредактировать узел, используйте `EditorInterface.edit_node`.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[editor_data.cpp, строка 1454](../source/editor/f0240d0efbe692.html#f119)

Снять выделение.

<a id="entry-5c4731c980aeca"></a>

### `get_selected_nodes() → Node[]`

[editor_data.cpp, строка 1413](../source/editor/f0240d0efbe692.html#f116)

Возвращает список выбранных узлов.

<a id="entry-f6a792f8cc3683"></a>

### `get_top_selected_nodes() → Node[]`

[editor_data.cpp, строка 1400](../source/editor/f0240d0efbe692.html#f115)

Возвращает список только верхних выбранных узлов, исключая дочерние. Это полезно для выполнения операций преобразования (их перемещения, вращения и т. д.).
Например, если есть узел A с дочерним узлом B и родственным узлом C, то выбор всех трех приведет к тому, что этот метод вернет только A и C. Изменение глобального преобразования A повлияет на глобальное преобразование B, поэтому нет необходимости изменять B отдельно.

<a id="entry-063423d8e8eaae"></a>

### `get_transformable_selected_nodes() → Node[]`

Возвращает список только верхних выбранных узлов, исключая дочерние. Это полезно для выполнения операций преобразования (перемещения, вращения и т. д.). См. `get_top_selected_nodes`.

**deprecated** Вместо этого используйте `get_top_selected_nodes`.

<a id="entry-24c5669dd0c416"></a>

### `remove_node(node: Node) → void`

[editor_data.cpp, строка 1305](../source/editor/f0240d0efbe692.html#f108)

Удаляет узел из выбора.

## Сигналы

<a id="entry-ef6888f1c72ec2"></a>

### `selection_changed()`

Удаляет узел из выбора.

## Реализация в исходниках

- [editor/editor_data.cpp](../source/editor/f0240d0efbe692.html)
- [editor/editor_data.h](../source/editor/76f8238dcc4aed.html)
