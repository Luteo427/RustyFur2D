# Flex Panels

[Алфавитный указатель](../Функции.md)

## flexpanel_calculate_layout

`flexpanel_calculate_layout(node, [width], [height], [direction], [dirty])` → `Undefined`

**Статус** — Pure=`false`.

Рассчитает планировку выбранного узла и его детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, с которого можно начать расчеты. |
| `width` | `[Real,undefined]` | Необязательный | Ширина зоны для расчета компоновки. |
| `height` | `[Real,undefined]` | Необязательный | Высота участка для расчета компоновки. |
| `direction` | `Enum.flexpanel_direction` | Необязательный | Направленность, которой следует следовать при расчете макета. |
| `dirty` | `Bool` | Необязательный | Принудительно ли требовать выполнения каких-либо функций, связанных с принятием мер (невыполнение true). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Calculates the layout for the selected node and its children.

`node` — The node to start the layout calculations from.

`width` — The width of the area to calculate the layout over.

`height` — The height of the area to calculate the layout over.

`direction` — The direction the layout calculation should follow.

`dirty` — Whether to force the calling of any measure functions (defaults to true).

</details>

**Особенности применения**

- Требуется, чтобы вы выполняли эту функцию по крайней мере один раз до использования макетных положений узла, иначе все положения узла (и его детских узлов) будут равны 0.
- Функция занимает ширину и высоту, где корневой узел "местен" для расчета компоновки.
- Вы можете видеть эти измерения как окончательное разрешение холста, где ваша компоновка активирована, например, при создании полноэкранного интерфейса, эти измерения будут равны размеру окна вашей игры, или для интерфейса, который размещен в небольшом окне вашей игры, они будут размерами этого окна.

[Карточка темы](../Темы/Flex_Panels.md#p-dfdb716a56df) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_calculate_layout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_calculate_layout.htm)

## flexpanel_create_node

`flexpanel_create_node([struct_or_json])` → `Pointer.FlexpanelNode`

**Статус** — Pure=`false`.

Создаёт узел Flex Gander.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct_or_json` | `String,Struct` | Необязательный | Струка или струнка JSON, описывающая настройки стиля и детские узлы для создания этой гибкой панели. |

Подсказка имён компилятора — `flexpanel_create_node([struct])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a Flexpanel node.

`struct_or_json` — A struct or JSON string that describes style settings and child nodes to set up this flexpanel.

</details>

**Особенности применения**

- Необязательно вы можете пройти струну JSON или struct, содержащую свойства узла, которые описаны здесь.
- Возвращенный узел может быть вставлен в другой узел в детстве.
- Это создает пустой узел.

[Карточка темы](../Темы/Flex_Panels.md#p-f7218e45a160) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_create_node.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_create_node.htm)

## flexpanel_delete_node

`flexpanel_delete_node(node, [recursive])` → `Undefined`

**Статус** — Pure=`false`.

Удалить узел FlexSkall.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, подлежащий исключению. |
| `recursive` | `Bool` | Необязательный | Следует ли исключить все детские узлы (false по умолчанию). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Deletes a Flexpanel node.

`node` — The node to be deleted.

`recursive` — Whether all child nodes should be deleted (false by default).

</details>

**Особенности применения**

- Это исключает узел n_root и всех его детей.

[Карточка темы](../Темы/Flex_Panels.md#p-e8e35a08a29b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_delete_node.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_delete_node.htm)

## flexpanel_node_get_child

`flexpanel_node_get_child(root, indexOrName)` → `Pointer.FlexpanelNode`

**Статус** — Pure=`false`.

Возвращает детский узел данного узла либо по индексу, либо по имени, undefined, если имя используется вне диапазона. Если используется имя, поиск производится рекурсивно через все детские узлы, и первый совпадающий узел в глубине, первый траверсальный, возвращается.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `indexOrName` | `Real,String` | Обязательный | Указатель ребенка, который должен получить имя узел, или строки его имени был присвоен. |

Подсказка имён компилятора — `flexpanel_node_get_child(node,indexOrName)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the child node of the given node either by index or name, undefined if out of range. If name is used then the search is done recursively through all the child nodes and the first matching node in a depth first traversal is returned.

`root` — The node.

`indexOrName` — The index of the child to get or a string of the name the node has been given.

</details>

**Особенности применения**

- Функция принимает один из двух видов значений, которые используются для поиска ребенка:
- Эта функция будет возвращена undefined, если ребенок не будет найден (например, индекс был вне диапазона или имя не было найдено).

[Карточка темы](../Темы/Flex_Panels.md#p-09e16709dab7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child.htm)

## flexpanel_node_get_child_hash

`flexpanel_node_get_child_hash(root, hashOrName)` → `Pointer.FlexpanelNode`

**Статус** — Pure=`false`.

Возвращает детский узел данного узла по его имени или по хешированию его имени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `hashOrName` | `Real,String` | Обязательный | Гашиш ребенка, чтобы получить или строки имени узла, был присвоен. |

Подсказка имён компилятора — `flexpanel_node_get_child_hash(node,hashOrName)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the child node of the given node by its name or the hash of its name.

`root` — The node.

`hashOrName` — The hash of the child to get or a string of the name the node has been given.

</details>

**Особенности применения**

- В Create году, это получает хэш струн "сжигать" и хранит его в переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-d5b5c76f8a63) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child_hash.htm)

## flexpanel_node_get_data

`flexpanel_node_get_data(root)` → `Struct`

**Статус** — Pure=`false`.

Возвращает данные struct данного узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

Подсказка имён компилятора — `flexpanel_node_get_data(node)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the data struct of the given node.

`root` — The node.

</details>

**Особенности применения**

- Если узел был предоставлен члену данных в его первоначальном struct или JSON, когда он был создан, это возвращает это.
- Если при создании узла не был установлен член данных, то он будет инициализирован с пустыми данными struct, и функция вернется, так что вы сможете заполучить его вместе с членами.
- Возвращенный struct не является копией данных узла struct и является ссылкой на этот struct напрямую, так что изменение struct повлияет на данные, возвращенные в будущих звонках для этой функции на том же узле.

[Карточка темы](../Темы/Flex_Panels.md#p-d814b27d736b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_data.htm)

## flexpanel_node_get_measure_function

`flexpanel_node_get_measure_function(root)` → `Function`

**Статус** — Pure=`false`.

Возвращает функцию измерения данного узла. `undefined' означает, что функция измерения не установлена на этом узле.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

Подсказка имён компилятора — `flexpanel_node_get_measure_function(node)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the measure function of the given node. `undefined` means that measure function is not set on this node.

`root` — The node.

</details>

**Особенности применения**

- Это получает функцию измерения узла _нода и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-aed77c6e433a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_measure_function.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_measure_function.htm)

## flexpanel_node_get_name

`flexpanel_node_get_name(root)` → `String`

**Статус** — Pure=`true`.

Возвращает имя указанного узла, undefined, если имя не установлено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

Подсказка имён компилятора — `flexpanel_node_get_name(node)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the name of the given node, undefined if no name is set.

`root` — The node.

</details>

**Особенности применения**

- Первоначально он был установлен либо через название собственности в начале struct, либо через flexpanel_node_set_name.
- Это получает название узла _нода и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-4e4ec18f3836) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_name.htm)

## flexpanel_node_get_num_children

`flexpanel_node_get_num_children(root)` → `Real`

**Статус** — Pure=`false`.

Возвращает количество детских узлов данного узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

Подсказка имён компилятора — `flexpanel_node_get_num_children(node)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the number of child nodes of the given node.

`root` — The node.

</details>

**Особенности применения**

- Вы можете использовать это значение для итерации от 0 до возвращенного значения - 1 и извлечения каждого детского узла, переведя индекс в flexpanel_node_get_child.

[Карточка темы](../Темы/Flex_Panels.md#p-e0fa25de87e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_num_children.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_num_children.htm)

## flexpanel_node_get_parent

`flexpanel_node_get_parent(root)` → `Pointer.FlexpanelNode`

**Статус** — Pure=`true`.

Возвращает родителя данного узла, undefined, если родитель не является родителем.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

Подсказка имён компилятора — `flexpanel_node_get_parent(node)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the parent of the given node, undefined if no parent.

`root` — The node.

</details>

**Особенности применения**

- Это получает родитель узла _нода и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-3fc935cfca92) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_parent.htm)

## flexpanel_node_get_struct

`flexpanel_node_get_struct(root)` → `Struct`

**Статус** — Pure=`false`.

Возвращает данные компоновки данного узла в виде struct. Это те же самые данные, которые могут быть переданы в flexpanel_create_node().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

Подсказка имён компилятора — `flexpanel_node_get_struct(node)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the layout data of the given node as a struct. This is the same data that can be passed into flexpanel_create_node().

`root` — The node.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ struct, возвращенный этой функцией, не может быть расширен в отладчике при включении отладки в режиме реального времени. Его содержимое можно проверить, если вы остановите игру в отладчике.
- Этот struct соответствует описанной здесь структуре и может быть перенесен в flexpanel_create_node для создания нового компоновочного дерева, использующего те же свойства.
- Это получает struct для узла _node и создает новый узел с использованием тех же данных.

[Карточка темы](../Темы/Flex_Panels.md#p-4b4ab27ad2bc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_struct.htm)

## flexpanel_node_insert_child

`flexpanel_node_insert_child(root, node, index)` → `Undefined`

**Статус** — Pure=`false`.

Вставить узел в качестве ребенка в прошедший родительский узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Родительский узел. |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет вставлен в детстве. |
| `index` | `Real` | Обязательный | Указатель, на котором следует вставить ребенка. |

Подсказка имён компилятора — `flexpanel_node_insert_child(node,child,index)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Inserts the node as a child of the passed parent node.

`root` — The parent node.

`node` — The node to be inserted as a child.

`index` — The index at which to insert the child.

</details>

**Особенности применения**

- Вы должны указать его индекс, который контролирует место, где ребенок находится в иерархии родителей, что в таком случае повлияет на его расположение (если только тип положения ребенка не является абсолютным).
- Вы можете использовать этот индекс для получения детского узла от родителя с помощью flexpanel_node_get_child.
- Это создает корневой узел и затем запускает повторную петлю, чтобы вставить несколько детских узлов в корневый узел.

[Карточка темы](../Темы/Flex_Panels.md#p-e9d9f6324fb0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_insert_child.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_insert_child.htm)

## flexpanel_node_layout_get_position

`flexpanel_node_layout_get_position(node, [relative])` → `Struct`

**Статус** — Pure=`true`.

Возвращает расчетное положение компоновки узла в виде struct: {слева, верхняя, ширина, высота, нижняя, нижняя, правая, обтекаемая, направление, закладка Left, plaaddingTop, papdingBottom, mainLeft, rightRight, largToip, playBottom}.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который нужно поставить под сомнение. |
| `relative` | `Bool` | Необязательный | если true затем возвращенные корды в struct году относятся к родительнице, в противном случае они являются абсолютными (и включают положение родителей), дефолт равен true (так что относительные корды возвращаются) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the calculated node layout position as a struct: {left, top, width, height, bottom, right, hadOverflow, direction, paddingLeft, paddingRight, paddingTop, paddingBottom, marginLeft, marginRight, marginToip, marginBottom}.

`node` — The node to be queried.

`relative` — if true then returned coords in struct are relative to parent, otherwise they are absolute (and include parents position), default is true (so relative coords are returned)

</details>

**Особенности применения**

- По умолчанию возвратное положение должно быть относительно положения базового контейнера.
- Наиболее полезными для использования расчетных схем являются левые, верхние, ширина и высота (например, создание примера объекта, рисование прямоугольника и т.д.).
- В возвращаемой статье будут содержаться следующие члены:

[Карточка темы](../Темы/Flex_Panels.md#p-9beac0090b43) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_layout_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_layout_get_position.htm)

## flexpanel_node_remove_all_children

`flexpanel_node_remove_all_children(root)` → `Undefined`

**Статус** — Pure=`false`.

Удаляет всех детей узла. ПРИМЕЧАНИЕ: Дети не удаляются.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Родительский узел. |

Подсказка имён компилятора — `flexpanel_node_remove_all_children(node)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Removes all the children of the node. NOTE: Children are not deleted.

`root` — The parent node.

</details>

**Особенности применения**

- Информацию о том, как это влияет на каждый детский узел, можно прочитать в разделе flexpanel_node_remove_child.
- Это удаляет всех детей из узла n_root.

[Карточка темы](../Темы/Flex_Panels.md#p-c134d13d4bde) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_all_children.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_all_children.htm)

## flexpanel_node_remove_child

`flexpanel_node_remove_child(root, node)` → `Undefined`

**Статус** — Pure=`false`.

Удаляет ребенка из прошедшего родительского узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Родительский узел. |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет удален в детстве. |

Подсказка имён компилятора — `flexpanel_node_remove_child(node,child)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Removes a child from the passed parent node.

`root` — The parent node.

`node` — The node to be removed as a child.

</details>

**Особенности применения**

- После этого детский узел больше не будет включаться в планшетное дерево, где он был, и фактически станет "коричневым" его собственным деревом.
- Это получает первого ребенка с узла n_root и удаляет его от родителя.

[Карточка темы](../Темы/Flex_Panels.md#p-20fa4b14abec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_child.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_child.htm)

## flexpanel_node_set_measure_function

`flexpanel_node_set_measure_function(root, function)` → `undefined`

**Статус** — Pure=`false`.

Устанавливает функцию измерения узла. При расчете компоновки и необходимости измерения (существуют различные причины, по которым это может произойти или может не произойти, т.е. если у родителей абсолютная ширина и высота) будет названа соответствующая функция GML, и она должна вернуть struct с участниками "вольт" с расчетной шириной и/или "высотой" с расчетной высотой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `function` | `Function` | Обязательный | Функция, которая должна выполняться при расчете компоновки. Принимает следующие аргументы (ширина, ширина, высота, высота) ширина и высота Типа: 0 (undefined), 1 (точно) или 2 (большинство). |

Подсказка имён компилятора — `flexpanel_node_set_measure_function(node,function)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets the measure function of the node. When a layout is calculated and a measurement is required (there are various reasons why this may or may not happen, i.e. if parents have absolute widths and heights) then the given GML function will be called and it should return a struct with members `width` with the calculated width and/or `height` with the calculated height.

`root` — The node.

`function` — The function to be executed when calculate layout is done. Accepts the following arguments (width, widthType, height, heightType) the widthType and heightType are either 0 (undefined), 1 (exactly) or 2 (at most).

</details>

**Особенности применения**

- Функция измерения для листьевого узла выполняется при расчете его компоновки и необходимости измерения для узлов, что может не всегда требоваться (т.е. в случае, если он уже имеет определенный размер).
- Предоставленная функция получит четыре аргумента: (width, width_type, power, height_type).
- Функция измерения должна возвращать struct с переменными ширины и высоты (или по крайней мере один из них).

[Карточка темы](../Темы/Flex_Panels.md#p-a8620e153408) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_measure_function.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_measure_function.htm)

## flexpanel_node_set_name

`flexpanel_node_set_name(root, name)` → `undefined`

**Статус** — Pure=`false`.

Устанавливает название узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `root` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `name` | `String` | Обязательный | Новое имя, которое нужно поставить на узел. |

Подсказка имён компилятора — `flexpanel_node_set_name(node,name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets the name of the node.

`root` — The node.

`name` — The new name to set on the node.

</details>

[Карточка темы](../Темы/Flex_Panels.md#p-427c243a8d60) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_name.htm)

## flexpanel_node_style_get_align_content

`flexpanel_node_style_get_align_content(node)` → `Enum.flexpanel_align`

**Статус** — Pure=`true`.

Эта функция получает регулировку содержания узла. Если "флексная обертка" установлена на 'flexpanel_wrap.wrap' или 'flexpanel_wrap. Обратно', то любые предметы, переполняемые по главной оси, будут располагаться через новые линии на поперечной оси.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the alignment of the content of the node. If "flex wrap" is set to `flexpanel_wrap.wrap` or `flexpanel_wrap.reverse`, any items overflowing along the main axis will be laid out across new lines on the cross axis. The "align content" property controls how those wrapped lines are distributed along the cross axis.

`node` — The node.

</details>

**Особенности применения**

- См.: гармоническое содержание flexpanel_node_style_set_align_content
- Это получает значение конвергенции узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-e19bfa518a0f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_content.htm)

## flexpanel_node_style_get_align_items

`flexpanel_node_style_get_align_items(node)` → `Enum.flexpanel_align`

**Статус** — Pure=`true`.

Эта функция обеспечивает регулировку элементов узла, который контролирует, как неабсолютные дети гибкого контейнера совмещаются по своей поперечной оси (т.е. направление, перпендикулярное направлению гибкого анализа).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the alignment of the items of the node. This controls how the non-absolute children of a flex container are aligned along its cross axis (i.e. the direction perpendicular to the flex direction)

`node` — The node.

</details>

**Особенности применения**

- См.: Согласование пунктов / flexpanel_node_style_set_align_items
- Это получает стоимость узловой части и хранит ее в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-29f6fb5d02c6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_items.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_items.htm)

## flexpanel_node_style_get_align_self

`flexpanel_node_style_get_align_self(node)` → `Enum.flexpanel_align`

**Статус** — Pure=`true`.

Эта функция получает отрегулирование выбранного узла. Это же означает и "отдельные элементы". Однако вместо того, чтобы быть примененными к контейнеру, это применяется непосредственно к детскому узлу и влияет на его поперечное расположение внутри контейнера. Это имущество превышает значение "относительные предметы", установленное для базового контейнера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the alignment of the selected node. This is the same as "align items". However, instead of being applied to a container, this is applied directly to a child node, and affects its cross-axis alignment within its container. This property overrides the "align items" value set for its parent container.

`node` — The node.

</details>

**Особенности применения**

- См.: &amp;quot; Свободное самосознание &amp;quot; flexpanel_node_style_set_align_self.
- Это получает коренное само значение узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-681cb472ce51) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_self.htm)

## flexpanel_node_style_get_aspect_ratio

`flexpanel_node_style_get_aspect_ratio(node)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает отношение высоты узла к его углу. Это соотношение размеров должно поддерживаться и соответствовать горизонтальной оси. Например, соотношение ширины `1' приведет к квадратному узлу, `2' будет представлять собой прямоугольник 2:1, ширина которого в два раза превышает его высоту, 0,5' сделает ширину вдвое меньше высоты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the node's aspect ratio. This is the aspect ratio that the node must maintain and corresponds to the horizontal axis. For example, an aspect ratio of `1` will result in a square node, `2` will be a 2:1 rectangle where its width is twice as much as its height, `0.5` will make the width half the size of the height.

`node` — The node.

</details>

**Особенности применения**

- См.: Соотношение / flexpanel_node_style_set_aspect_ratio
- Это получает отношение углового узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-87f91e9e6c38) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_aspect_ratio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_aspect_ratio.htm)

## flexpanel_node_style_get_border

`flexpanel_node_style_get_border(node, edge)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает границу выбранного узла. Граница действует так же, как и подкладка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the border of the selected node. Border acts the same as padding.

`node` — The node.

`edge` — The selected edge.

</details>

**Особенности применения**

- См.: Граница flexpanel_node_style_set_border
- Это получает общую границу узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-965ca8a7420e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_border.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_border.htm)

## flexpanel_node_style_get_direction

`flexpanel_node_style_get_direction(node)` → `Enum.flexpanel_direction`

**Статус** — Pure=`true`.

Эта функция получает направление выбранного узла. Это расположение узла и его детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the direction of the selected node. This is the layout direction of the node and its children.

`node` — The node.

</details>

**Особенности применения**

- См.: Формуляр-ориентир flexpanel_node_style_set_direction
- Это получает направление расположения узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-53d891e10f67) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_direction.htm)

## flexpanel_node_style_get_display

`flexpanel_node_style_get_display(node)` → `Enum.flexpanel_display`

**Статус** — Pure=`true`.

Эта функция получает настройку отображения выбранного узла. Отключить узел. Это может быть одно из следующих значений: * `flexpanel_display.flex' (по умолчанию): поведение компоновки по умолчанию. * `flexpanel_display.none': Отключить узел. Это эффективно функционирует как узел, удаляемый с дерева, поскольку он не включен ни в какие расчеты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the display setting of the selected node. The display setting controls which layout mode the node follows. It can be one of the following values: * `flexpanel_display.flex` (default): The default layout behaviour. * `flexpanel_display.none`: Disables the node. This effectively functions as the node being removed from the tree, as it's not included in any calculations.

`node` — The node.

</details>

**Особенности применения**

- См.: Показать / flexpanel_node_style_set_display
- Это получает режим отображения узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-cf5918abb492) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_display.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_display.htm)

## flexpanel_node_style_get_flex

`flexpanel_node_style_get_flex(node)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает значение гибкого параметра выбранного узла. Flex является короткой для свойств "флекс-расту" и "флекс-спектора". Она будет действовать как "флекс-раст" когда значение положительное, и "флекс-сокращение" когда оно отрицательно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the flex value of the selected node. Flex is shorthand for the "flex grow" and "flex shrink" properties. It will act as "flex grow" when the value is positive, and "flex shrink" when it's negative.

`node` — The node.

</details>

**Особенности применения**

- См.: Flex/flexpanel_node_style_set_flex
- Это получает значение гибкого узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-3860525b479b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex.htm)

## flexpanel_node_style_get_flex_basis

`flexpanel_node_style_get_flex_basis(node)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает гибкое основание выбранного узла. Flex - это размер по умолчанию предмета внутри его гибкого контейнера до применения любого гибкого роста или сокращения. Для резервуара ряда это влияет на ширину, а для контейнера колонки - на высоту.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the flex basis of the selected node. Flex basis is the default size of an item within its flex container before any flex grow or shrink is applied. For a row container this affects the width, and for a column container this affects the height.

`node` — The node.

</details>

**Особенности применения**

- См.: Flex Basic / flexpanel_node_style_set_flex_basis
- Это получает значение гибкой основы узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-f5da83e6d638) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_basis.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_basis.htm)

## flexpanel_node_style_get_flex_direction

`flexpanel_node_style_get_flex_direction(node)` → `Enum.flexpanel_flex_direction`

**Статус** — Pure=`true`.

Эта функция получает гибкое направление выбранного узла. Направление Flex - это направление, в котором устанавливаются неабсолютные дети узла. Это направление известно как основная ось, и перпендикулярно этому направлению называется поперечная ось.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the flex direction of the selected node. Flex direction is the direction in which non-absolute children of the node are laid out. This direction is known as the main axis, and the direction perpendicular to this is known as the cross axis.

`node` — The node.

</details>

**Особенности применения**

- См.: Направление Flex/flexpanel_node_style_set_flex_direction
- Это получает гибкое направление узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-3efa4c18c5d8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_direction.htm)

## flexpanel_node_style_get_flex_grow

`flexpanel_node_style_get_flex_grow(node)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает плавное развитие выбранного узла. Flex выращивает контроль за тем, как узел растет в его гибком контейнере в зависимости от оставшегося пространства в контейнере. Это положительное значение веса с по умолчанию 1. Например, наличие 400px контейнера с 40px узлом и затем узел со значением "flex растёт" `1' даст второму узлу любое оставшееся пространство внутри контейнера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the flex grow of the selected node. Flex grow controls how the node grows within its flex container depending on the remaining space in the container. It's a positive weight value with a default of 1. For example, having a 400px container with a 40px node and then a node with a "flex grow" value of `1` will give the second node any remaining space within the container.

`node` — The node.

</details>

**Особенности применения**

- См.: Flex Grow / flexpanel_node_style_set_flex_grow
- Это дает значение гибкого роста узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-d8228b258311) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_grow.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_grow.htm)

## flexpanel_node_style_get_flex_shrink

`flexpanel_node_style_get_flex_shrink(node)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает гибкое сужающее значение выбранного узла. Флекс-углубитель контролирует, как узел уменьшается в своем гибком контейнере при переливании. Это положительное значение веса с по умолчанию 1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the flex shrink of the selected node. Flex shrink controls how the node shrinks within its flex container when there is overflow. It's a positive weight value with a default of 1.

`node` — The node.

</details>

**Особенности применения**

- См.: Flex Shrink / flexpanel_node_style_set_flex_shrink
- Это получает значение гибкого сокращения узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-bfd9e16fe842) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_shrink.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_shrink.htm)

## flexpanel_node_style_get_flex_wrap

`flexpanel_node_style_get_flex_wrap(node)` → `Enum.flexpanel_wrap`

**Статус** — Pure=`true`.

Эта функция получает флекс-упаковку выбранного узла. Флекс-упаковка контролирует то, что происходит, когда дети в контейнере переполнены по главной оси. По умолчанию они переполняются или уменьшаются в зависимости от их свойств.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the flex wrap of the selected node. Flex wrap controls what happens when children in the container have overflown on the main axis. By default, they will overflow or shrink depending on their properties.

`node` — The node.

</details>

**Особенности применения**

- См.: Flex Wrap / flexpanel_node_style_set_flex_wrap
- Это получает значение гибкой обертки узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-8b25d7c66ab3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_wrap.htm)

## flexpanel_node_style_get_gap

`flexpanel_node_style_get_gap(node, gutter)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает зазор выбранного узла с выбранной стороны. Проем представляет собой дополнительное расстояние между каждой строкой и колонкой гибкого контейнера и влияет на расстояния между детскими узлами. Вы можете применить к обеим осям или только к рядам или столбцам.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `gutter` | `Enum.flexpanel_gutter` | Обязательный | Выбранная сточная труба (колонка/брос/все). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the gap of the selected node on the selected side. Gap is the added distance between each row and column of the flex container and affects distances between child nodes. You can apply to both axes or apply only to rows or columns.

`node` — The node to be set.

`gutter` — The selected gutter (column/row/all).

</details>

**Особенности применения**

- Это дает общий пробел узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-10b0e171bc86) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_gap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_gap.htm)

## flexpanel_node_style_get_height

`flexpanel_node_style_get_height(node)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает высоту выбранного узла. Высота означает высоту "приграничного ящика" узла, который представляет собой коллективный размер содержания узла, прокладки и границы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the height of the selected node. Height refers to the height of the "border box" of the node, which is the collective size of the node's content, padding and border.

`node` — The node.

</details>

**Особенности применения**

- См.: Вид и высота flexpanel_node_style_set_height.
- Это получает высоту узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-13fccf163885) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_height.htm)

## flexpanel_node_style_get_justify_content

`flexpanel_node_style_get_justify_content(node)` → `Enum.flexpanel_justify`

**Статус** — Pure=`true`.

Эта функция получает обоснование содержимого узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the node's contents justification. Justification controls how the non-absolute children of a flex container are aligned along its main axis (i.e. the direction of the "flex direction").

`node` — The node.

</details>

**Особенности применения**

- См.: Обосновать содержание / flexpanel_node_style_set_justify_content
- Это получает оправданное значение контента узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-a9c4609add70) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_justify_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_justify_content.htm)

## flexpanel_node_style_get_margin

`flexpanel_node_style_get_margin(node, edge)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает предел выбранного узла. Маргин - это пространство вокруг узла. Вы можете определить его для всех краев или для конкретного края.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the margin of the selected node. Margin is the space around the outside of the node. You can define it for all edges or for a specific edge.

`node` — The node.

`edge` — The selected edge.

</details>

**Особенности применения**

- См.: Маргин/flexpanel_node_style_set_margin
- Это получает общую очертания узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-89ffc8015b1f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_margin.htm)

## flexpanel_node_style_get_max_height

`flexpanel_node_style_get_max_height(node)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает максимальную высоту, которую должен поддерживать узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the maximum height the node must maintain.

`node` — The node.

</details>

**Особенности применения**

- См. Min/Max Width и Высота flexpanel_node_style_set_max_height
- Это получает максимальную высоту узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-cee4b8050eef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_height.htm)

## flexpanel_node_style_get_max_width

`flexpanel_node_style_get_max_width(node)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает максимальную ширину, которую должен поддерживать узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the maximum width the node must maintain.

`node` — The node.

</details>

**Особенности применения**

- См. Min/Max Width и Высота flexpanel_node_style_set_max_width
- Это получает максимальную ширину узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-58b7bb119437) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_width.htm)

## flexpanel_node_style_get_min_height

`flexpanel_node_style_get_min_height(node)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает минимальную высоту, которую должен поддерживать узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the minimum height the node must maintain.

`node` — The node.

</details>

**Особенности применения**

- См. Min/Max Width и Высота flexpanel_node_style_set_min_height
- Это получает минимальную высоту узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-82f53ee05aaf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_height.htm)

## flexpanel_node_style_get_min_width

`flexpanel_node_style_get_min_width(node)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает минимальную ширину, которую должен поддерживать узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the minimum width the node must maintain.

`node` — The node.

</details>

**Особенности применения**

- См. Min/Max Width и Высота flexpanel_node_style_set_min_width
- Это получает минимальную ширину узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-86501b8bc5ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_width.htm)

## flexpanel_node_style_get_padding

`flexpanel_node_style_get_padding(node, edge)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает закладку выбранного узла. Падинг - это расстояние между внутренними краями узла и его детьми. Вы можете определить его для всех краев или для конкретного края.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the padding of the selected node. Padding is the spacing between the inner edges of the node and its children. You can define it for all edges or for a specific edge.

`node` — The node.

`edge` — The selected edge.

</details>

**Особенности применения**

- См.: Пальто flexpanel_node_style_set_padding
- Это делает общий набор узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-27a3b0bd7003) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_padding.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_padding.htm)

## flexpanel_node_style_get_position

`flexpanel_node_style_get_position(node, edge)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает место стиля узла. В замыкаемом положении определяется расстояние между краем узла и тем же краем узла его родителя, причем положительные значения движут узел в сторону центра, а отрицательные значения - в сторону центра. Например, значение "левого" `20' поместит левый край 20 пикселей вправо от левого края родителя. "правое" значение `40' переместит узел, так что его правый край будет 40 пикселей слева от материнского узла, без изменения узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the node's style position. Inset position define the distance between an edge of the node and the same edge of its parent's node, with positive values moving the node toward the centre, and negative values moving it away from the centre. For example, a `left` value of `20` will place the node's left edge 20 pixels to the right of the parent's left edge. A `right` value of `40` will move the node so its right edge is 40 pixels to the left of its parent's, without resizing the node.

`node` — The node.

`edge` — The selected edge.

</details>

**Особенности применения**

- См.: Входы / flexpanel_node_style_set_position
- Это получает левое встроенное положение узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-ae06c128379e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position.htm)

## flexpanel_node_style_get_position_type

`flexpanel_node_style_get_position_type(node)` → `Enum.flexpanel_position_type`

**Статус** — Pure=`true`.

Эта функция получает тип позиции узла. Тип положения узла может быть любой из следующих строк: * "flex place_prective_type. contror" (по умолчанию): этот узел будет участвовать в потоке базового контейнера и займет в нем место. Встраиваемые положения ( &amp;quot; Flex Table_ree.least &amp;quot; , &amp;quot; Flex Table_ree.top &amp;quot; и т.д.) будут относительно относиться к положению узла в потоке. * "Flex Globe_pression_type. Абсолютное": этот узел удаляется из потока его материнской группы и не занимает места. Встроенное положение будет соответствовать блоку, содержащемуся в тайне, который может не являться его непосредственным родником. * Flex Globe_pression_type.static: Узел будет вести себя как "flex Gall_Stail_Type. Ratiorial" (относительно), за исключением того, что он будет игнорировать входы и не будет создавать блок-содержащий для своих детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the node's position type. Position type of a node can be any one of the following strings: * `flexpanel_position_type.relative` (default): This node will participate in the flow of its parent container and will take up space in it. Inset positions (`flexpanel_edge.left`, `flexpanel_edge.top`, etc.) will be relative to the node's position within the flow. * `flexpanel_position_type.absolute`: This node is removed from the flow of its parent and will not take up space. Inset positions will be relative to the Containing Block which may not be its direct parent. * `flexpanel_position_type.static`: The node will behave like `flexpanel_position_type.relative` except it will ignore insets and will not form a Containing Block for its children.

`node` — The node.

</details>

**Особенности применения**

- См.: Тип положения flexpanel_node_style_set_position_type
- Это получает тип позиции узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-a3426149903b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position_type.htm)

## flexpanel_node_style_get_width

`flexpanel_node_style_get_width(node)` → `Struct`

**Статус** — Pure=`true`.

Эта функция получает ширину выбранного узла. Видт означает ширину "приграничного ящика" узла, который представляет собой коллективный размер содержимого узла, прокладки и границы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the width of the selected node. Width refers to the width of the "border box" of the node, which is the collective size of the node's content, padding and border.

`node` — The node.

</details>

**Особенности применения**

- См.: Вид и высота flexpanel_node_style_set_width.
- Это получает ширину узла и хранит его в местной переменной.

[Карточка темы](../Темы/Flex_Panels.md#p-74bd7a8c7760) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_width.htm)

## flexpanel_node_style_set_align_content

`flexpanel_node_style_set_align_content(node, align)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет соответствие содержания узла. Если упаковка установлена на `flexpanel_wrap.wrap' или `flexpanel_wrap. Обратно', то любые предметы, переполняемые по главной оси, будут располагаться через новые линии на поперечной оси. "Определенное содержание" обеспечивает контроль за тем, как эти завернутые линии распределяются по поперечной оси. Вы можете выбрать из следующих значений: * `flexpanel_align.flex_start' (по умолчанию): Привязка завернутых линий к началу поперечной оси контейнера. * `flexpanel_align.flex_end': Свободные завернутые линии до конца поперечной оси контейнера. * `flexpanel_align. протяжение': Стретчатые завернутые линии, соответствующие высоте поперечной оси контейнера. * `flexpanel_align.center': Обёрнутые линии в центре поперечной оси контейнера. * `flexpanel_align.space_between': Равномерное пространство через поперечную ось контейнера, деля оставшееся пространство между линиями. * `flexpanel_align.space_around': аналогично `flexpanel_align.space_between', но распределяет пространство перед первым ребенком и после последнего ребенка. * `flexpanel_align.space_evenly': По аналогии с `flexpanel_align.space_around', расстояние между краями и детьми и между каждым детским узлом является абсолютно одинаковым.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `align` | `Enum.flexpanel_align` | Обязательный | Выбранное согласование. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the alignment of the content of the node. If wrapping is set to `flexpanel_wrap.wrap` or `flexpanel_wrap.reverse`, any items overflowing along the main axis will be laid out across new lines on the cross axis. The "align content" property controls how those wrapped lines are distributed along the cross axis. You can choose from the following values: * `flexpanel_align.flex_start` (default): Align wrapped lines to the start of the container's cross axis. * `flexpanel_align.flex_end`: Align wrapped lines to the end of the container's cross axis. * `flexpanel_align.stretch`: Stretch wrapped lines to match the height of the container's cross axis. * `flexpanel_align.center`: Align wrapped lines in the center of the container's cross axis. * `flexpanel_align.space_between`: Evenly space wrapped lines across the container's cross axis, distributing remaining space between the lines. * `flexpanel_align.space_around`: Similar to `flexpanel_align.space_between` but distributes the space before the first child and after the last child as well. * `flexpanel_align.space_evenly`: Similar to `flexpanel_align.space_around` but the spacing between the edges and the children, and between each child node, is exactly the same.

`node` — The node to be set.

`align` — The selected alignment.

</details>

**Особенности применения**

- Это устанавливает соответствие содержания узла между пространством.

[Карточка темы](../Темы/Flex_Panels.md#p-6f2da5530cf2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_content.htm)

## flexpanel_node_style_set_align_items

`flexpanel_node_style_set_align_items(node, align)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция определяет согласование элементов узла. Это контролирует то, как неабсолютные дети гибкого контейнера совмещаются по его поперечной оси (т.е. направление, перпендикулярное "гибкому направлению"). Вы можете выбрать из следующих значений: * `flexpanel_align.Raping' (по умолчанию): Размораживание детей в зависимости от размера поперечной оси. * `flexpanel_align.flex_start': Привязать детей к началу поперечной оси. * `flexpanel_align.flex_end': Привязать детей к концу поперечной оси. * `flexpanel_align.center': Привязать детей к центру поперечной оси. * `flexpanel_align.base': Объединить детей в соответствии с общим базовым уровнем. Индивидуальные дети могут быть установлены в качестве базового показателя для их родителей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `align` | `Enum.flexpanel_align` | Обязательный | Выбранное согласование. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the alignment of the items of the node. This controls how the non-absolute children of a flex container are aligned along its cross axis (i.e. the direction perpendicular to the "flex direction"). You can choose from the following values: * `flexpanel_align.stretch` (default): Stretch children to fit the size of the cross axis. * `flexpanel_align.flex_start`: Align children to the start of the cross axis. * `flexpanel_align.flex_end`: Align children to the end of the cross axis. * `flexpanel_align.center`: Align children to the centre of the cross axis. * `flexpanel_align.baseline`: Align children along a common baseline. Individual children can be set to be the reference baseline for their parents.

`node` — The node to be set.

`align` — The selected alignment.

</details>

**Особенности применения**

- Это устанавливает гармонизирующие элементы узла в центр.

[Карточка темы](../Темы/Flex_Panels.md#p-5868955b3bd3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_items.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_items.htm)

## flexpanel_node_style_set_align_self

`flexpanel_node_style_set_align_self(node, align)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет регулировку выбранного узла. Это же означает и "отрегулированные элементы".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `align` | `Enum.flexpanel_align` | Обязательный | Выбранное согласование. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the alignment of the selected node. This is the same as "align items". However, instead of being applied to a container, this is applied directly to a child node, and affects its cross-axis alignment within its container. This property overrides the "align items" value set for its parent container.

`node` — The node to be set.

`align` — The selected alignment.

</details>

**Особенности применения**

- Это устанавливает соединение узла в центр.

[Карточка темы](../Темы/Flex_Panels.md#p-9946d671946d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_self.htm)

## flexpanel_node_style_set_aspect_ratio

`flexpanel_node_style_set_aspect_ratio(node, value)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет отношение высоты узла к его углу. Это соотношение размеров должно поддерживаться и соответствовать горизонтальной оси. Например, соотношение ширины `1' приведет к квадратному узлу, `2' будет представлять собой прямоугольник 2:1, ширина которого в два раза превышает его высоту, 0,5' сделает ширину в два раза меньше высоты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который нужно установить. |
| `value` | `Real` | Обязательный | Стоимость |

Подсказка имён компилятора — `flexpanel_node_style_set_aspect_ratio(node,aspect_ratio)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the node's aspect ratio. This is the aspect ratio that the node must maintain and corresponds to the horizontal axis. For example, an aspect ratio of `1` will result in a square node, `2` will be a 2:1 rectangle where its width is twice as much as its height, `0.5` will make the width half the size of the height.

`node` — The node to set.

`value` — The value

</details>

**Особенности применения**

- Это определяет соотношение между углом и углом 1.

[Карточка темы](../Темы/Flex_Panels.md#p-197e596f724f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_aspect_ratio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_aspect_ratio.htm)

## flexpanel_node_style_set_border

`flexpanel_node_style_set_border(node, edge, size)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает границу выбранного узла. Пограничный режим действует так же, как и закладка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |
| `size` | `Real` | Обязательный | Выбор размера границы |

Подсказка имён компилятора — `flexpanel_node_style_set_border(node,edge,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the border of the selected node. Border acts the same as padding.

`node` — The node to be set.

`edge` — The selected edge.

`size` — The selected border size

</details>

**Особенности применения**

- Это устанавливает границу узла для всех его краев до 10px.

[Карточка темы](../Темы/Flex_Panels.md#p-bb6e14ef9040) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_border.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_border.htm)

## flexpanel_node_style_set_direction

`flexpanel_node_style_set_direction(node, direction)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет направление планировки выбранного узла. Это направление компоновки узла и его детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `direction` | `Enum.flexpanel_direction` | Обязательный | Выбранное направление. |

Подсказка имён компилятора — `flexpanel_node_style_set_direction(node,flexpanel_direction)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the layout direction of the selected node. This is the layout direction of the node and its children.

`node` — The node to be set.

`direction` — The selected direction.

</details>

**Особенности применения**

- Это определяет направление расположения узла направо налево.

[Карточка темы](../Темы/Flex_Panels.md#p-5cbe5142079a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_direction.htm)

## flexpanel_node_style_set_display

`flexpanel_node_style_set_display(node, display)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет настройку выбранного узла. Вы можете выбрать из следующих значений: * `flexpanel_display.flex' (по умолчанию): поведение компоновки по умолчанию. * `flexpanel_display.none': Отключает узел. Это эффективно функционирует как узел, удаляемый с дерева, поскольку он не включен ни в какие расчеты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `display` | `Enum.flexpanel_display` | Обязательный | Выбранное отображение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the display setting of the selected node. The display setting controls which layout mode the node follows. You can choose from the following values: * `flexpanel_display.flex` (default): The default layout behaviour. * `flexpanel_display.none`: Disables the node. This effectively functions as the node being removed from the tree, as it's not included in any calculations.

`node` — The node to be set.

`display` — The selected display.

</details>

**Особенности применения**

- Это устанавливает режим отображения узла для него, фактически отключая его.

[Карточка темы](../Темы/Flex_Panels.md#p-51ae094fd19d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_display.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_display.htm)

## flexpanel_node_style_set_flex

`flexpanel_node_style_set_flex(node, flex)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает значение гибкого параметра выбранного узла. Flex является короткой для свойств "флекс-растения" и "флекс-ускорителя". Она будет действовать как "флекс-растение" при положительном значении, и "флекс-уменьшение" при отрицательном.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен |
| `flex` | `Real` | Обязательный | Значение гибкого параметра для этого |

Подсказка имён компилятора — `flexpanel_node_style_set_flex(node,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the flex value of the selected node. Flex is shorthand for the "flex grow" and "flex shrink" properties. It will act as "flex grow" when the value is positive, and "flex shrink" when it's negative.

`node` — The node to be set

`flex` — The flex value for this

</details>

**Особенности применения**

- Это устанавливает значение гибкого угла до -1, действующего в качестве значения гибкого сокращения, которое устанавливается на 1.

[Карточка темы](../Темы/Flex_Panels.md#p-99bcdd8e0b07) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex.htm)

## flexpanel_node_style_set_flex_basis

`flexpanel_node_style_set_flex_basis(node, value, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает гибкое основание выбранного узла. Flex - это размер по умолчанию предмета внутри его гибкого контейнера до применения любого гибкого роста или вырастания. В случае резервуара, состоящего из ряда, это влияет на ширину, а в случае контейнера колонки - на высоту.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `value` | `Real` | Обязательный | Выбранное значение гибкого метода |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Используемые единицы |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the flex basis of the selected node. Flex basis is the default size of an item within its flex container before any flex grow or shrink is applied. For a row container this affects the width, and for a column container this affects the height.

`node` — The node to be set.

`value` — The selected flex basis value

`unit` — The units to be used

</details>

**Особенности применения**

- Это создает флексную основу узла до 60px.

[Карточка темы](../Темы/Flex_Panels.md#p-27da8bf16649) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_basis.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_basis.htm)

## flexpanel_node_style_set_flex_direction

`flexpanel_node_style_set_flex_direction(node, direction)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет направление гибкого направления выбранного узла. Негибкое направление - это направление, в котором устанавливаются неабсолютные дети узла. Это направление известно как главная ось, а направление, перпендикулярное этому направлению, называется поперечной осью. Вы можете выбрать из следующих значений: * `flexpanel_flex_direction.column' (по умолчанию): Вернуть детей сверху вниз. * `flexpanel_flex_direction.row': Объединить детей слева направо. * `flexpanel_flex_direction.column_reverse': Объединить детей с низом на верх. * `flexpanel_flex_direction.row_reverse': Объединить детей справа налево.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `direction` | `Enum.flexpanel_flex_direction` | Обязательный | Выбранное направление. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the flex direction of the selected node. Flex direction is the direction in which non-absolute children of the node are laid out. This direction is known as the main axis, and the direction perpendicular to this is known as the cross axis. You can choose from the following values: * `flexpanel_flex_direction.column` (default): Align children from top to bottom. * `flexpanel_flex_direction.row`: Align children from left to right. * `flexpanel_flex_direction.column_reverse`: Align children from bottom to top. * `flexpanel_flex_direction.row_reverse`: Align children from right to left.

`node` — The node to be set.

`direction` — The selected direction.

</details>

**Особенности применения**

- Это устанавливает направление гибкого направления узла в колонку.

[Карточка темы](../Темы/Flex_Panels.md#p-d1613015ebcf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_direction.htm)

## flexpanel_node_style_set_flex_grow

`flexpanel_node_style_set_flex_grow(node, grow)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает плавный рост выбранного узла. Flex - контроль за тем, как узел растет в его гибком контейнере в зависимости от оставшегося пространства в контейнере. Это положительное значение веса с по умолчанию 1. Например, наличие контейнера с 400px с 40px узлом и затем узла с значением "флекс роста" `1' даст второму узлу любое оставшееся пространство внутри контейнера. Любые другие значения, помимо 1, определяют, как калибруется узел по отношению к другим растягивающимся узлам в том же контейнере, например. Узел с более высоким значением будет иметь больше размера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `grow` | `Real` | Обязательный | Выбранный коэффициент роста |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the flex grow of the selected node. Flex grow controls how the node grows within its flex container depending on the remaining space in the container. It's a positive weight value with a default of 1. For example, having a 400px container with a 40px node and then a node with a "flex grow" value of `1` will give the second node any remaining space within the container. Any values other than 1 determine how a node is sized against other growing nodes in the same container, e.g. the node with a larger value will be given more size.

`node` — The node to be set.

`grow` — The selected grow factor

</details>

**Особенности применения**

- Это устанавливает значение гибкого роста узла на 1.

[Карточка темы](../Темы/Flex_Panels.md#p-7ef121627b09) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_grow.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_grow.htm)

## flexpanel_node_style_set_flex_shrink

`flexpanel_node_style_set_flex_shrink(node, shrink)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает гибкое сужающее значение выбранного узла. Флекс-мозговый мозг контролирует, как узел уменьшается в своем гибком контейнере при переливании. Это положительное значение веса с 1. Любые другие значения, кроме 1, определяют, как узел сжимается по отношению к другим растягивающимся узлам в том же контейнере.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `shrink` | `Real` | Обязательный | Выбранный коэффициент уменьшения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the flex shrink of the selected node. Flex shrink controls how the node shrinks within its flex container when there is overflow. It's a positive weight value with a default of 1. Any values other than 1 determine how a node is shrinked against other growing nodes in the same container.

`node` — The node to be set.

`shrink` — The selected shrink factor

</details>

**Особенности применения**

- Это устанавливает значение гибкого сокращения узла на 1.

[Карточка темы](../Темы/Flex_Panels.md#p-da1270748dfa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_shrink.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_shrink.htm)

## flexpanel_node_style_set_flex_wrap

`flexpanel_node_style_set_flex_wrap(node, align)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает флекс-верт выбранного узла. Флекс-упаковка контролирует то, что происходит, когда дети в контейнере переполнены по главной оси. По умолчанию они будут переливаться или уменьшаться в зависимости от их свойств. Вы можете выбрать из следующих значений: * "flex plack_wrap.no_wrap" (по умолчанию): поведение по умолчанию, отсутствие обертки * "flex plack_wrap.wrap": Детские узлы завернуты в переполненном состоянии, причем каждая новая линия устанавливается на поперечной оси * "Flex play_wrap.wrap_rever": Детские узлы завернуты, но порядок линий обращен вспять

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `align` | `Enum.flexpanel_wrap` | Обязательный | Выбранная обертка. |

Подсказка имён компилятора — `flexpanel_node_style_set_flex_wrap(node,wrap)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the flex wrap of the selected node. Flex wrap controls what happens when children in the container have overflown on the main axis. By default, they will overflow or shrink depending on their properties. You can choose from the following values: * `flexpanel_wrap.no_wrap` (default): Default behaviour, no wrapping * `flexpanel_wrap.wrap`: Child nodes are wrapped on overflow, with each new line being placed on the cross axis * `flexpanel_wrap.wrap_reverse`: Child nodes are wrapped but the order of the lines is reversed

`node` — The node to be set.

`align` — The selected wrap.

</details>

[Карточка темы](../Темы/Flex_Panels.md#p-3fc182b9af0b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_wrap.htm)

## flexpanel_node_style_set_gap

`flexpanel_node_style_set_gap(node, gutter, size)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает проем выбранного узла для выбранных стоек. Проем представляет собой дополнительное расстояние между каждой строкой и колонкой гибкого контейнера и влияет на расстояния между детскими узлами. Вы можете применить к обеим осям или только к рядам или столбцам.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `gutter` | `Enum.flexpanel_gutter` | Обязательный | Выбранная сточная труба (колонка/брос/все). |
| `size` | `Real` | Обязательный | Размер выбранного пробела |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the gap of the selected node for the selected gutters. Gap is the added distance between each row and column of the flex container and affects distances between child nodes. You can apply to both axes or apply only to rows or columns.

`node` — The node to be set.

`gutter` — The selected gutter (column/row/all).

`size` — The selected gap size

</details>

**Особенности применения**

- Это создает разрыв узла для всех стоков до 10 px.

[Карточка темы](../Темы/Flex_Panels.md#p-9df4fa069148) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_gap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_gap.htm)

## flexpanel_node_style_set_height

`flexpanel_node_style_set_height(node, height, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет высоту выбранного узла. Высота означает высоту "приграничного ящика" узла, который представляет собой коллективный размер содержания узла, прокладки и границы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, высота которого должна быть установлена. |
| `height` | `Real` | Обязательный | Высоту выбранного. |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Единицы измерения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the height of the selected node. Height refers to the height of the "border box" of the node, which is the collective size of the node's content, padding and border.

`node` — The node whose height should be set.

`height` — The selected height.

`unit` — The units to use for the value

</details>

[Карточка темы](../Темы/Flex_Panels.md#p-776263fc5bea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_height.htm)

## flexpanel_node_style_set_justify_content

`flexpanel_node_style_set_justify_content(node, justify)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет обоснование содержания узла. Обоснование контролирует, каким образом неабсолютные дети гибкого контейнера совмещаются по его основной оси (т.е. - направление гибкого направления). Вы можете выбрать из следующих значений: * `flexpanel_justify.start' (по умолчанию): Привязать детей к началу основной оси, установленной в "гибком направлении". * `flexpanel_justify.flex_end': Привязать детей к концу основной оси, действуя как противоположное "гибкому направлению". * `flexpanel_justify.center': Привязать детей к центру основной оси. * `flexpanel_justify.space_between': Сооружать детей от начала контейнера до конца, вставив между каждым ребенком пространство для заполнения контейнера. * `flexpanel_justify.space_around': аналогично `flexpanel_justify.space_between', но распределяет пространство до первого и после последнего ребенка. * `flexpanel_justify.space_evenly': По аналогии с `flexpanel_justify.space_around', расстояние между краями и детьми и между каждым детским узлом является абсолютно одинаковым.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `justify` | `Enum.flexpanel_justify` | Обязательный | Обоснование использования |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the node's contents justification. Justification controls how the non-absolute children of a flex container are aligned along its main axis (i.e. the direction of the flex direction). You can choose from the following values: * `flexpanel_justify.start` (default): Align children to the start of the main axis, as set in "flex direction". * `flexpanel_justify.flex_end`: Align children to the end of the main axis, acting as the opposite of "flex direction". * `flexpanel_justify.center`: Align children to the centre of the main axis. * `flexpanel_justify.space_between`: Align children from the start of the container to the end, inserting space between each child to fill the container. * `flexpanel_justify.space_around`: Similar to `flexpanel_justify.space_between` but distributes the space before the first child and after the last child as well. * `flexpanel_justify.space_evenly`: Similar to `flexpanel_justify.space_around` but the spacing between the edges and the children, and between each child node, is exactly the same.

`node` — The node to be set.

`justify` — The justification to use

</details>

**Особенности применения**

- Это устанавливает оправданное содержание узла между космосом.

[Карточка темы](../Темы/Flex_Panels.md#p-1eec8998afc3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_justify_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_justify_content.htm)

## flexpanel_node_style_set_margin

`flexpanel_node_style_set_margin(node, edge, size, [unit])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает предел выбранного узла. Маргин - это пространство вокруг узла. Вы можете определить его для всех краев или для конкретного края.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |
| `size` | `Real` | Обязательный | Выбранный размер прокладки |
| `unit` | `Enum.flexpanel_unit` | Необязательный | Используемые единицы |

Подсказка имён компилятора — `flexpanel_node_style_set_margin(node,edge,value,[unit])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the margin of the selected node. Margin is the space around the outside of the node. You can define it for all edges or for a specific edge.

`node` — The node to be set.

`edge` — The selected edge.

`size` — The selected padding size

`unit` — The units to be used

</details>

**Особенности применения**

- Это устанавливает предел узла для всех его краев до 10px.

[Карточка темы](../Темы/Flex_Panels.md#p-17c2471ea97e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_margin.htm)

## flexpanel_node_style_set_max_height

`flexpanel_node_style_set_max_height(node, value, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает максимальную высоту, которую должен поддерживать узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, поведение которого следует установить. |
| `value` | `Real` | Обязательный | Значение использования |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Единицы измерения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the maximum height the node must maintain.

`node` — The node whose behaviour should be set.

`value` — The value to use

`unit` — The units to use for the value

</details>

**Особенности применения**

- Это устанавливает максимальную высоту узла до 300px.

[Карточка темы](../Темы/Flex_Panels.md#p-1693ada3ec8f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_height.htm)

## flexpanel_node_style_set_max_width

`flexpanel_node_style_set_max_width(node, value, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает максимальную ширину, которую должен поддерживать узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, поведение которого следует установить. |
| `value` | `Real` | Обязательный | Значение использования |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Единицы измерения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the maximum width the node must maintain.

`node` — The node whose behaviour should be set.

`value` — The value to use

`unit` — The units to use for the value

</details>

**Особенности применения**

- Это устанавливает максимальную ширину узла до 400px.

[Карточка темы](../Темы/Flex_Panels.md#p-c31161cae939) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_width.htm)

## flexpanel_node_style_set_min_height

`flexpanel_node_style_set_min_height(node, value, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает минимальную высоту, которую должен поддерживать узел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, поведение которого следует установить. |
| `value` | `Real` | Обязательный | Значение использования |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Единицы измерения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the minimum height the node must maintain.

`node` — The node whose behaviour should be set.

`value` — The value to use

`unit` — The units to use for the value

</details>

**Особенности применения**

- Это устанавливает минимальную высоту узла до 60px.

[Карточка темы](../Темы/Flex_Panels.md#p-4247d258bdca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_height.htm)

## flexpanel_node_style_set_min_width

`flexpanel_node_style_set_min_width(node, value, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает минимальную ширину узла, которую он должен поддерживать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, поведение которого следует установить. |
| `value` | `Real` | Обязательный | Значение использования |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Единицы измерения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the minimum width the node must maintain.

`node` — The node whose behaviour should be set.

`value` — The value to use

`unit` — The units to use for the value

</details>

**Особенности применения**

- Это устанавливает минимальную ширину узла до 120px.

[Карточка темы](../Темы/Flex_Panels.md#p-6548735700b2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_width.htm)

## flexpanel_node_style_set_padding

`flexpanel_node_style_set_padding(node, edge, size, [unit])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает накладки выбранного узла. Падинг - это расстояние между внутренними краями узла и его детьми. Вы можете определить его для всех краев или для конкретного края. Для узлов, не имеющих определенной ширины/высоты, это будет увеличивать ширину/высоту.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |
| `size` | `Real` | Обязательный | Выбранный размер прокладки |
| `unit` | `Enum.flexpanel_unit` | Необязательный | Используемые единицы |

Подсказка имён компилятора — `flexpanel_node_style_set_padding(node,edge,value,[unit])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the padding of the selected node. Padding is the spacing between the inner edges of the node and its children. You can define it for all edges or for a specific edge. For nodes that don't have a defined width/height, this will increase the width/height.

`node` — The node to be set.

`edge` — The selected edge.

`size` — The selected padding size

`unit` — The units to be used

</details>

**Особенности применения**

- Это устанавливает закладку узла для всех его краев до 10px.

[Карточка темы](../Темы/Flex_Panels.md#p-5625dc21bf1f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_padding.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_padding.htm)

## flexpanel_node_style_set_position

`flexpanel_node_style_set_position(node, edge, value, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает положение включения на узле. Расстояние между краем узла и тем же краем узла его родителя определяется положительными значениями, движущими узел в сторону центра, а отрицательные значения - отделяющими его от центра. Например, значение "левого" `20' поместит левый край 20 пикселей вправо от левого края родителя. "правое" значение `40' переместит узел, так что его правый край будет 40 пикселей слева от материнского узла, без изменения узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `edge` | `Enum.flexpanel_edge` | Обязательный | Выбранный край. |
| `value` | `Real` | Обязательный | Стоимость |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Используемые единицы |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets an inset position on the node. Inset position defines the distance between an edge of the node and the same edge of its parent's node, with positive values moving the node toward the centre, and negative values moving it away from the centre. For example, a `left` value of `20` will place the node's left edge 20 pixels to the right of the parent's left edge. A `right` value of `40` will move the node so its right edge is 40 pixels to the left of its parent's, without resizing the node.

`node` — The node to be set.

`edge` — The selected edge.

`value` — The value

`unit` — The units to be used

</details>

**Особенности применения**

- Это устанавливает тип положения узла до абсолютного, а затем левое положение до 20px и верхнее положение до 40px.

[Карточка темы](../Темы/Flex_Panels.md#p-22ee609e2a86) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position.htm)

## flexpanel_node_style_set_position_type

`flexpanel_node_style_set_position_type(node, value)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает тип положения узла. Тип положения узла может быть любой из следующих строк: * "flex place_prective_type. contror" (по умолчанию): этот узел будет участвовать в потоке базового контейнера и займет в нем место. Встраиваемые положения ( &amp;quot; Flex Table_ree.least &amp;quot; , &amp;quot; Flex Table_ree.top &amp;quot; и т.д.) будут относительно относиться к положению узла в потоке. * "Flex Globe_pression_type. Абсолютное": этот узел удаляется из потока его материнской группы и не занимает места. Встроенное положение будет соответствовать блоку, содержащемуся в тайне, который может не являться его непосредственным родником. * Flex Globe_pression_type.static: Узел будет вести себя как "flex Gall_Stail_Type. Ratiorial" (относительно), за исключением того, что он будет игнорировать входы и не будет создавать блок-содержащий для своих детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, который будет установлен. |
| `value` | `Enum.flexpanel_position_type` | Обязательный | Тип положения, который следует использовать |

Подсказка имён компилятора — `flexpanel_node_style_set_position_type(node,type)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the node's position type. Position type of a node can be any one of the following strings: * `flexpanel_position_type.relative` (default): This node will participate in the flow of its parent container and will take up space in it. Inset positions (`flexpanel_edge.left`, `flexpanel_edge.top`, etc.) will be relative to the node's position within the flow. * `flexpanel_position_type.absolute`: This node is removed from the flow of its parent and will not take up space. Inset positions will be relative to the Containing Block which may not be its direct parent. * `flexpanel_position_type.static`: The node will behave like `flexpanel_position_type.relative` except it will ignore insets and will not form a Containing Block for its children.

`node` — The node to be set.

`value` — The position type to use

</details>

**Особенности применения**

- Это устанавливает тип положения узла до абсолютного, а затем левое положение до 20px и верхнее положение до 40px.

[Карточка темы](../Темы/Flex_Panels.md#p-9910d61fabf6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position_type.htm)

## flexpanel_node_style_set_width

`flexpanel_node_style_set_width(node, width, unit)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет ширину выбранного узла.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `node` | `Pointer.FlexpanelNode` | Обязательный | Узел, ширина которого должна быть установлена. |
| `width` | `Real` | Обязательный | Выбранная ширина. |
| `unit` | `Enum.flexpanel_unit` | Обязательный | Единицы измерения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the width of the selected node. Width refers to the width of the "border box" of the node, which is the collective size of the node's content, padding and border.

`node` — The node whose width should be set.

`width` — The selected width.

`unit` — The units to use for the value

</details>

[Карточка темы](../Темы/Flex_Panels.md#p-1f54f0657345) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_width.htm)
