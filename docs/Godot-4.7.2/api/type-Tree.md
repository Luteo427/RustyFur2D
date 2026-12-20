# Tree

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Tree.xml)

Элемент управления, используемый для отображения набора внутренних [TreeItem](type-TreeItem.md) в иерархической структуре.

Элемент управления, используемый для отображения набора внутренних [TreeItem](type-TreeItem.md) в иерархической структуре. Элементы дерева можно выбирать, разворачивать и сворачивать. Дерево может иметь несколько столбцов с пользовательскими элементами управления, такими как [LineEdit](type-LineEdit.md), кнопки и всплывающие окна. Это может быть полезно для структурированных отображений и взаимодействий.
Деревья строятся с помощью кода, используя объекты [TreeItem](type-TreeItem.md) для создания структуры. У них один корень, но несколько корней можно имитировать с помощью `hide_root`:



```gdscript
func _ready():
	var tree = Tree.new()
	var root = tree.create_item()
	tree.hide_root = true
	var child1 = tree.create_item(root)
	var child2 = tree.create_item(root)
	var subchild1 = tree.create_item(child1)
	subchild1.set_text(0, "Subchild1")
```




```csharp
public override void _Ready()
{
	var tree = new Tree();
	TreeItem root = tree.CreateItem();
	tree.HideRoot = true;
	TreeItem child1 = tree.CreateItem(root);
	TreeItem child2 = tree.CreateItem(root);
	TreeItem subchild1 = tree.CreateItem(child1);
	subchild1.SetText(0, "Subchild1");
}
```



Чтобы перебрать все объекты [TreeItem](type-TreeItem.md) в объекте [Tree](type-Tree.md), используйте `TreeItem.get_next` и `TreeItem.get_first_child` после получения корня с помощью `get_root`. Вы можете использовать `Object.free` для [TreeItem](type-TreeItem.md), чтобы удалить его из [Tree](type-Tree.md).
**Инкрементный поиск:** Как и [ItemList](type-ItemList.md) и [PopupMenu](type-PopupMenu.md), [Tree](type-Tree.md) поддерживает поиск в списке, пока элемент управления находится в фокусе. Нажмите клавишу, которая совпадает с первой буквой имени элемента, чтобы выбрать первый элемент, начинающийся с данной буквы. После этого есть два способа выполнить инкрементный поиск: 1) Нажмите ту же клавишу еще раз до истечения времени ожидания, чтобы выбрать следующий элемент, начинающийся с той же буквы. 2) Нажмите клавиши с буквами, которые совпадают с остальной частью слова до истечения времени ожидания, чтобы сопоставить, чтобы напрямую выбрать нужный элемент. Оба эти действия будут сброшены в начало списка, если длительность тайм-аута прошла с момента регистрации последнего нажатия клавиши. Вы можете настроить длительность тайм-аута, изменив `ProjectSettings.gui/timers/incremental_search_max_interval_msec`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[tree.cpp, строка 5779](../source/scene/a0ddb8fe56d1d0.html#f239)

Убирает дерево объектов. Это убирает все предметы.
Печатает ошибку в консоли и не разрешает убирать дерево от объектов если вызов происходит во время выбора мышкой.

<a id="entry-03a0146309129c"></a>

### `create_item(parent: TreeItem = null, index: int = -1) → TreeItem`

[tree.cpp, строка 5613](../source/scene/a0ddb8fe56d1d0.html#f227)

Создает элемент в дереве и добавляет его как дочерний элемент `parent`, который может быть либо допустимым [TreeItem](type-TreeItem.md), либо `null`.
Если `parent` равен `null`, корневой элемент будет родителем, или новый элемент будет сам корнем, если дерево пустое.
Новый элемент будет `index`-ым дочерним элементом parent, или он будет последним дочерним элементом, если не хватает родственных элементов.
Выводит ошибку и возвращает `null`, если вызвано во время выбора мышью, или если `parent` не принадлежит этому дереву.

<a id="entry-971acb6f745ec7"></a>

### `deselect_all() → void`

[tree.cpp, строка 5751](../source/scene/a0ddb8fe56d1d0.html#f237)

Отменяет выбор всех элементов дерева (строк и столбцов). В режиме `SELECT_MULTI` также удаляет курсор выбора.

<a id="entry-c99508d9b22208"></a>

### `edit_selected(force_edit: bool = false) → bool`

[tree.cpp, строка 4500](../source/scene/a0ddb8fe56d1d0.html#f194)

Редактирует выбранный элемент дерева, как будто он был нажат.
Либо элемент должен быть установлен как редактируемый с помощью `TreeItem.set_editable`, либо `force_edit` должен быть `true`.
Возвращает `true`, если элемент можно редактировать. Не выполняется, если ни один элемент не выбран.

<a id="entry-0078790c01cf87"></a>

### `ensure_cursor_is_visible() → void`

[tree.cpp, строка 6140](../source/scene/a0ddb8fe56d1d0.html#f263)

Делает текущую сфокусированную ячейку видимой.
Это прокрутит дерево, если необходимо. В режиме `SELECT_ROW` это не будет выполнять горизонтальную прокрутку, так как все ячейки в выбранной строке сфокусированы логически.
**Примечание:** Несмотря на название этого метода, сам курсор фокуса виден только в режиме `SELECT_MULTI`.

<a id="entry-a68e8a2b71d48b"></a>

### `get_button_id_at_position(position: Vector2) → int`

[tree.cpp, строка 7018](../source/scene/a0ddb8fe56d1d0.html#f301)

Модификаторы `const`

Возвращает идентификатор кнопки в `position` или -1, если кнопки нет.

<a id="entry-61de0ea83e0b6a"></a>

### `get_column_at_position(position: Vector2) → int`

[tree.cpp, строка 6895](../source/scene/a0ddb8fe56d1d0.html#f296)

Модификаторы `const`

Возвращает индекс столбца в `position` или -1, если элемента нет.

<a id="entry-dc3d0889ede905"></a>

### `get_column_expand_ratio(column: int) → int`

[tree.cpp, строка 5883](../source/scene/a0ddb8fe56d1d0.html#f247)

Модификаторы `const`

Возвращает коэффициент расширения, назначенный столбцу.

<a id="entry-7d5939b174ae86"></a>

### `get_column_title(column: int) → String`

[tree.cpp, строка 6318](../source/scene/a0ddb8fe56d1d0.html#f269)

Модификаторы `const`

Возвращает заголовок столбца.

<a id="entry-55cf409d5a8994"></a>

### `get_column_title_alignment(column: int) → int`

[tree.cpp, строка 6350](../source/scene/a0ddb8fe56d1d0.html#f273)

Модификаторы `const`

Перечисление результата `HorizontalAlignment`

Возвращает выравнивание заголовка столбца.

<a id="entry-779c243da5ca16"></a>

### `get_column_title_direction(column: int) → int`

[tree.cpp, строка 6366](../source/scene/a0ddb8fe56d1d0.html#f275)

Модификаторы `const`

Перечисление результата `Control.TextDirection`

Возвращает базовое направление написания заголовка столбца.

<a id="entry-c5ab09847a31cd"></a>

### `get_column_title_language(column: int) → String`

[tree.cpp, строка 6381](../source/scene/a0ddb8fe56d1d0.html#f277)

Модификаторы `const`

Возвращает код языка заголовка столбца.

<a id="entry-4f1010b3d06370"></a>

### `get_column_title_tooltip_text(column: int) → String`

[tree.cpp, строка 6328](../source/scene/a0ddb8fe56d1d0.html#f271)

Модификаторы `const`

Возвращает текст всплывающей подсказки заголовка столбца.

<a id="entry-28ccadfa1859ef"></a>

### `get_column_width(column: int) → int`

[tree.cpp, строка 6008](../source/scene/a0ddb8fe56d1d0.html#f256)

Модификаторы `const`

Возвращает ширину столбца в пикселях.

<a id="entry-1b0dc05f7e7d48"></a>

### `get_custom_drawing_canvas_item() → RID`

[tree.h, строка 912](../source/scene/bb61d960a34043.html#f6)

Модификаторы `const`

Возвращает внутренний элемент холста, предназначенный для пользовательской отрисовки. См. `TreeItem.set_custom_draw_callback`.
**Примечание:** Этот элемент холста автоматически очищается при каждом вызове отрисовки дерева.

<a id="entry-c39e5a502fffba"></a>

### `get_custom_popup_rect() → Rect2`

[tree.cpp, строка 6099](../source/scene/a0ddb8fe56d1d0.html#f261)

Модификаторы `const`

Возвращает прямоугольник для пользовательских всплывающих окон (popup). Помощник для создания пользовательских элементов управления ячейками, которые отображают всплывающее окно. См. `TreeItem.set_cell_mode`.

<a id="entry-12f57656bbbd96"></a>

### `get_drop_section_at_position(position: Vector2) → int`

[tree.cpp, строка 6927](../source/scene/a0ddb8fe56d1d0.html#f297)

Модификаторы `const`

Возвращает раздел сброса в позиции `position`, разрешённый включенными `DropModeFlags`.
- `-1`, если позиция **над** элементом. Обычно используется для вставки как предыдущего родственного элемента.
- `0`, если позиция **на** элементе. Обычно используется для вставки как последнего дочернего элемента.
- `1`, если позиция **под** элементом, когда у элемента нет дочерних элементов. Обычно используется для вставки как следующего родственного элемента. Если у элемента *есть* дочерние элементы, этот раздел всё ещё достижим при наведении слева от стрелки свёртывания элемента и ниже.
- `2`, если позиция **под** элементом, когда у элемента есть дочерние элементы. Обычно используется для вставки как первого дочернего элемента.
- `-100`, если позиция не находится ни над одним элементом или не установлены `DropModeFlags`.
См. `DropModeFlags` для описания каждой области сброса. Чтобы получить элемент, к которому относится возвращаемый раздел сброса, используйте `get_item_at_position`.

<a id="entry-1c0d5f2bba0fc5"></a>

### `get_edited() → TreeItem`

[tree.cpp, строка 5911](../source/scene/a0ddb8fe56d1d0.html#f252)

Модификаторы `const`

Возвращает текущий редактируемый элемент. Может использоваться с `item_edited` для получения измененного элемента.



```gdscript
func _ready():
	$Tree.item_edited.connect(on_Tree_item_edited)

func on_Tree_item_edited():
	print($Tree.get_edited()) # Этот элемент только что был отредактирован (например, проверен).
```




```csharp
public override void _Ready()
{
	GetNode<Tree>("Tree").ItemEdited += OnTreeItemEdited;
}

public void OnTreeItemEdited()
{
	GD.Print(GetNode<Tree>("Tree").GetEdited()); // Этот элемент только что был отредактирован (например, проверен).
}
```

<a id="entry-ba8357349cc05d"></a>

### `get_edited_column() → int`

[tree.cpp, строка 5915](../source/scene/a0ddb8fe56d1d0.html#f253)

Модификаторы `const`

Возвращает столбец для текущего редактируемого элемента.

<a id="entry-af67ee438335fb"></a>

### `get_item_area_rect(item: TreeItem, column: int = -1, button_index: int = -1) → Rect2`

Модификаторы `const`

Возвращает область прямоугольника для указанного [TreeItem](type-TreeItem.md). Если указан `column`, получить только положение и размер этого столбца, в противном случае получить прямоугольник, содержащий все столбцы. Если указан индекс кнопки, будет возвращен прямоугольник этой кнопки.

<a id="entry-63ad2f0f6abd03"></a>

### `get_item_at_position(position: Vector2) → TreeItem`

[tree.cpp, строка 6986](../source/scene/a0ddb8fe56d1d0.html#f300)

Модификаторы `const`

Возвращает элемент дерева в указанной позиции (относительно исходной позиции дерева).

<a id="entry-c6325bb8e02680"></a>

### `get_next_selected(from: TreeItem) → TreeItem`

[tree.cpp, строка 5919](../source/scene/a0ddb8fe56d1d0.html#f254)

Возвращает следующий выбранный [TreeItem](type-TreeItem.md) после указанного или `null`, если достигнут конец.
Если `from` равен `null`, возвращается первый выбранный элемент.

<a id="entry-ffdab73e261091"></a>

### `get_pressed_button() → int`

[tree.cpp, строка 6211](../source/scene/a0ddb8fe56d1d0.html#f264)

Модификаторы `const`

Возвращает индекс последней нажатой кнопки.

<a id="entry-48a0f9475ebace"></a>

### `get_root() → TreeItem`

[tree.cpp, строка 5639](../source/scene/a0ddb8fe56d1d0.html#f228)

Модификаторы `const`

Возвращает корневой элемент дерева или `null`, если дерево пустое.

<a id="entry-a1acc0a561f16a"></a>

### `get_scroll() → Vector2`

[tree.cpp, строка 6386](../source/scene/a0ddb8fe56d1d0.html#f278)

Модификаторы `const`

Возвращает текущую позицию прокрутки.

<a id="entry-257dff23698271"></a>

### `get_selected() → TreeItem`

[tree.cpp, строка 5895](../source/scene/a0ddb8fe56d1d0.html#f249)

Модификаторы `const`

Возвращает текущий сфокусированный элемент или `null`, если ни один элемент не сфокусирован.
В режимах `SELECT_ROW` и `SELECT_SINGLE` сфокусированный элемент совпадает с выбранным элементом. В режиме `SELECT_MULTI` сфокусированный элемент — это элемент под курсором фокуса, не обязательно выбранный.
Чтобы получить текущий выбранный элемент(ы), используйте `get_next_selected`.

<a id="entry-e8b9c966cac512"></a>

### `get_selected_column() → int`

[tree.cpp, строка 5907](../source/scene/a0ddb8fe56d1d0.html#f251)

Модификаторы `const`

Возвращает текущий сфокусированный столбец или -1, если ни один столбец не сфокусирован.
В режиме `SELECT_SINGLE` сфокусированный столбец является выбранным столбцом. В режиме `SELECT_ROW` сфокусированный столбец всегда равен 0, если выбран какой-либо элемент. В режиме `SELECT_MULTI` сфокусированный столбец является столбцом под курсором фокуса, и не обязательно, чтобы был выбран какой-либо столбец.
Чтобы определить, выбран ли столбец элемента, используйте `TreeItem.is_selected`.

<a id="entry-1561f72a09e543"></a>

### `is_column_clipping_content(column: int) → bool`

[tree.cpp, строка 5889](../source/scene/a0ddb8fe56d1d0.html#f248)

Модификаторы `const`

Возвращает `true`, если для столбца включено отсечение (см. `set_column_clip_content`).

<a id="entry-07de27c2d4dbaf"></a>

### `is_column_expanding(column: int) → bool`

[tree.cpp, строка 5877](../source/scene/a0ddb8fe56d1d0.html#f246)

Модификаторы `const`

Возвращает `true`, если столбец поддерживает расширение (см. `set_column_expand`).

<a id="entry-76ee64e4ec246a"></a>

### `scroll_to_item(item: TreeItem, center_on_item: bool = false) → void`

[tree.cpp, строка 6397](../source/scene/a0ddb8fe56d1d0.html#f279)

Заставляет [Tree](type-Tree.md) перейти к указанному [TreeItem](type-TreeItem.md).

<a id="entry-93629525a644f4"></a>

### `set_column_clip_content(column: int, enable: bool) → void`

[tree.cpp, строка 5864](../source/scene/a0ddb8fe56d1d0.html#f245)

Позволяет включить обрезку содержимого столбца, игнорируя размер содержимого.

<a id="entry-8df1bb6c374812"></a>

### `set_column_custom_minimum_width(column: int, min_width: int) → void`

[tree.cpp, строка 5822](../source/scene/a0ddb8fe56d1d0.html#f242)

Переопределяет вычисленную минимальную ширину столбца. Его можно установить на `0`, чтобы восстановить поведение по умолчанию. Столбцы с флагом "Expand" будут использовать свой "min_width" аналогично `Control.size_flags_stretch_ratio`.

<a id="entry-be6ae2a0e4384f"></a>

### `set_column_expand(column: int, expand: bool) → void`

[tree.cpp, строка 5838](../source/scene/a0ddb8fe56d1d0.html#f243)

Если `true`, столбец будет иметь флаг «Expand» [Control](type-Control.md). Столбцы, имеющие флаг «Expand», будут использовать свой коэффициент расширения аналогично `Control.size_flags_stretch_ratio` (см. `set_column_expand_ratio`).

<a id="entry-da139cb0597653"></a>

### `set_column_expand_ratio(column: int, ratio: int) → void`

[tree.cpp, строка 5851](../source/scene/a0ddb8fe56d1d0.html#f244)

Устанавливает относительный коэффициент расширения для столбца. См. `set_column_expand`.

<a id="entry-a0abd6fb86b3a8"></a>

### `set_column_title(column: int, title: String) → void`

[tree.cpp, строка 6304](../source/scene/a0ddb8fe56d1d0.html#f268)

Задает заголовок столбца.

<a id="entry-d794ed6ad2344e"></a>

### `set_column_title_alignment(column: int, title_alignment: int) → void`

[tree.cpp, строка 6333](../source/scene/a0ddb8fe56d1d0.html#f272)

Аргумент `title_alignment` · Перечисление `HorizontalAlignment`

Устанавливает выравнивание заголовка столбца. Обратите внимание, что `@GlobalScope.HORIZONTAL_ALIGNMENT_FILL` не поддерживается для заголовков столбцов.

<a id="entry-3363a2a541fb6e"></a>

### `set_column_title_direction(column: int, direction: int) → void`

[tree.cpp, строка 6355](../source/scene/a0ddb8fe56d1d0.html#f274)

Аргумент `direction` · Перечисление `Control.TextDirection`

Устанавливает направление написания заголовка столбца.

<a id="entry-66aeb59ce6e9e2"></a>

### `set_column_title_language(column: int, language: String) → void`

[tree.cpp, строка 6371](../source/scene/a0ddb8fe56d1d0.html#f276)

Устанавливает языковой код заголовка указанного столбца `column` на `language`. Это используется для алгоритмов переноса строк и форматирования текста. Если `language` пустое значение, используется текущая локаль.

<a id="entry-e79b4327eb1bc3"></a>

### `set_column_title_tooltip_text(column: int, tooltip_text: String) → void`

[tree.cpp, строка 6323](../source/scene/a0ddb8fe56d1d0.html#f270)

Задает текст всплывающей подсказки для заголовка столбца.

<a id="entry-e6bb6ad4a2a9ae"></a>

### `set_selected(item: TreeItem, column: int) → void`

[tree.cpp, строка 5899](../source/scene/a0ddb8fe56d1d0.html#f250)

Выбирает указанный [TreeItem](type-TreeItem.md) и столбец.

## Свойства

<a id="entry-49878704c3e29b"></a>

### `allow_reselect`

Тип `bool` · Запись `set_allow_reselect` · Чтение `get_allow_reselect` · По умолчанию `false`

Если `true`, текущая выбранная ячейка может быть выбрана снова.

<a id="entry-4aa53eb845e50f"></a>

### `allow_rmb_select`

Тип `bool` · Запись `set_allow_rmb_select` · Чтение `get_allow_rmb_select` · По умолчанию `false`

Если `true`, щелчок правой кнопкой мыши может выбирать элементы.

<a id="entry-127a8e9f01bef7"></a>

### `allow_search`

Тип `bool` · Запись `set_allow_search` · Чтение `get_allow_search` · По умолчанию `true`

Если `true`, позволяет осуществлять навигацию по [Tree](type-Tree.md) с помощью буквенных клавиш посредством инкрементного поиска.

<a id="entry-a0c3f942d525a1"></a>

### `auto_tooltip`

Тип `bool` · Запись `set_auto_tooltip` · Чтение `is_auto_tooltip_enabled` · По умолчанию `true`

Если `true`, элементы дерева без назначенной подсказки отображают свой текст в качестве подсказки. См. также `TreeItem.get_tooltip_text` и `TreeItem.get_button_tooltip_text`.

<a id="entry-d9f7b0a7b24b87"></a>

### `clip_contents`

Тип `bool` · Запись `set_clip_contents` · Чтение `is_clipping_contents` · Переопределяет `Control` · По умолчанию `true`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Tree.

Включает, следует ли обрезать отрисовку дочерних элементов на основе [CanvasItem](type-CanvasItem.md) до прямоугольника этого элемента управления. Если `true`, части дочернего элемента, которые будут видны за пределами прямоугольника этого элемента управления, не будут отрисовываться и не будут получать входные данные.

<a id="entry-49204b75233d98"></a>

### `column_titles_visible`

Тип `bool` · Запись `set_column_titles_visible` · Чтение `are_column_titles_visible` · По умолчанию `false`

Если `true`, заголовки столбцов видны.

<a id="entry-a5cb8aebb53da8"></a>

### `columns`

Тип `int` · Запись `set_columns` · Чтение `get_columns` · По умолчанию `1`

Число столбцов.
Печатает ошибку в консоли и не разрешает изменять столбцы во время выбора их мышкой.

<a id="entry-222e67661615d2"></a>

### `drop_mode_flags`

Тип `int` · Запись `set_drop_mode_flags` · Чтение `get_drop_mode_flags` · По умолчанию `0`

Режим сброса как комбинация флагов OR. См. константы `DropModeFlags`. После сброса возвращается к `DROP_MODE_DISABLED`. Рекомендуется устанавливать это во время `Control._can_drop_data`.
Это управляет разделами сброса, т. е. принятием решения и отрисовкой возможных мест сброса на основе положения мыши.

<a id="entry-78beca87e1da81"></a>

### `enable_drag_unfolding`

Тип `bool` · Запись `set_enable_drag_unfolding` · Чтение `is_drag_unfolding_enabled` · По умолчанию `true`

Если `true`, элементы дерева будут разворачиваться при наведении курсора во время перетаскивания. Задержка, при которой это происходит, определяется параметром `dragging_unfold_wait_msec`.

<a id="entry-cb5879dfed48bd"></a>

### `enable_recursive_folding`

Тип `bool` · Запись `set_enable_recursive_folding` · Чтение `is_recursive_folding_enabled` · По умолчанию `true`

Если `true`, рекурсивное сворачивание включено для этого [Tree](type-Tree.md). Удерживание `Shift` при нажатии стрелки сворачивания или использование сочетаний клавиш `ui_right`/`ui_left` сворачивает или разворачивает [TreeItem](type-TreeItem.md) и всех его потомков.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Tree.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-a10149fc2f7521"></a>

### `hide_folding`

Тип `bool` · Запись `set_hide_folding` · Чтение `is_folding_hidden` · По умолчанию `false`

Если `true`, то складная стрелка скрыта.

<a id="entry-74a5800b736fd1"></a>

### `hide_root`

Тип `bool` · Запись `set_hide_root` · Чтение `is_root_hidden` · По умолчанию `false`

Если `true`, корень дерева скрыт.

<a id="entry-f50518b763d33f"></a>

### `scroll_hint_mode`

Тип `int` · Запись `set_scroll_hint_mode` · Чтение `get_scroll_hint_mode` · Перечисление `Tree.ScrollHintMode` · По умолчанию `0`

Будет отображаться способ отображения подсказок прокрутки (индикаторов, показывающих, что контент все еще можно прокручивать в определенном направлении).

<a id="entry-b35cd528fa8dbc"></a>

### `scroll_horizontal_enabled`

Тип `bool` · Запись `set_h_scroll_enabled` · Чтение `is_h_scroll_enabled` · По умолчанию `true`

Если `true`, включается горизонтальная прокрутка.

<a id="entry-a4fe2887b85060"></a>

### `scroll_vertical_enabled`

Тип `bool` · Запись `set_v_scroll_enabled` · Чтение `is_v_scroll_enabled` · По умолчанию `true`

Если `true`, включается вертикальная прокрутка.

<a id="entry-5287d3d079e738"></a>

### `select_mode`

Тип `int` · Запись `set_select_mode` · Чтение `get_select_mode` · Перечисление `Tree.SelectMode` · По умолчанию `0`

Позволяет сделать один или несколько выборов. См. константы `SelectMode`.

<a id="entry-92de7a8b5adf8f"></a>

### `tile_scroll_hint`

Тип `bool` · Запись `set_tile_scroll_hint` · Чтение `is_scroll_hint_tiled` · По умолчанию `false`

Если `true`, текстура подсказки прокрутки будет мозаичной, а не растянутой. См. `scroll_hint_mode`.

## Элементы темы

<a id="entry-d36457793fda9f"></a>

### `children_hl_line_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.27, 0.27, 0.27, 1)`

[Color](type-Color.md) линий связи между выбранным [TreeItem](type-TreeItem.md) и его дочерними элементами.

<a id="entry-6b863713c52d36"></a>

### `custom_button_font_highlight`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

[Color](type-Color.md) текста для ячейки режима `TreeItem.CELL_MODE_CUSTOM` при наведении на нее курсора.

<a id="entry-3f397fb8302b63"></a>

### `drop_on_item_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md), используемый для рисования контура подсветки при перетаскивании элементов, которые можно сбросить только «на» другие элементы.

<a id="entry-8f75d6b742ad66"></a>

### `drop_position_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) используется для рисования возможных мест сброса/перетаскивания. См. константы `DropModeFlags` для дальнейшего описания мест сброса.

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.7, 0.7, 0.7, 1)`

[Color](type-Color.md) текста элемента по умолчанию.

<a id="entry-376ca23ecf43dc"></a>

### `font_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

[Color](type-Color.md) текста для ячейки режима `TreeItem.CELL_MODE_CHECK`, когда она нередактируема (см. `TreeItem.set_editable`).

<a id="entry-89da1e6ad4a101"></a>

### `font_hovered_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

[Color](type-Color.md) текста используемый, когда на элемент наведен курсор, но он еще не выбран.

<a id="entry-f0af14d655c15c"></a>

### `font_hovered_dimmed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

[Color](type-Color.md) текста, используемый при наведении курсора на элемент, при наведении курсора на кнопку того же элемента в то же время.

<a id="entry-61e353a9430ac6"></a>

### `font_hovered_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при наведении указателя мыши на элемент и его выборе.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок текстового контура элемента.

<a id="entry-b53d2ecfe190c8"></a>

### `font_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при выборе элемента.

<a id="entry-fa00557d5a0616"></a>

### `guide_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.7, 0.7, 0.7, 0.25)`

[Color](type-Color.md) направляющей.

<a id="entry-48d8c0f9681a8b"></a>

### `parent_hl_line_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.27, 0.27, 0.27, 1)`

[Color](type-Color.md) линий связи между выбранным [TreeItem](type-TreeItem.md) и его родителями.

<a id="entry-06fb15a626d624"></a>

### `relationship_line_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.27, 0.27, 0.27, 1)`

[Color](type-Color.md) по умолчанию для линий взаимоотношений.

<a id="entry-f85c367ba296e4"></a>

### `scroll_hint_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

[Color](type-Color.md) используется для модуляции текстуры `scroll_hint`.

<a id="entry-4691aee206c34e"></a>

### `title_button_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

[Color](type-Color.md) текста по умолчанию кнопки заголовка.

<a id="entry-1f0d8f1a42d188"></a>

### `button_margin`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное расстояние между каждой кнопкой в ячейке.

<a id="entry-6da9cd99b927f6"></a>

### `check_h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное расстояние между флажком и текстом в ячейке режима `TreeItem.CELL_MODE_CHECK`.

<a id="entry-f7242ee62081f8"></a>

### `children_hl_line_width`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Ширина линий связи между выбранным [TreeItem](type-TreeItem.md) и его дочерними элементами.

<a id="entry-df375b51cc88c0"></a>

### `dragging_unfold_wait_msec`

Категория темы `constant` · Тип `int` · По умолчанию `500`

При перетаскивании элементов это время в миллисекундах, которое нужно подождать, пока элемент развернется.

<a id="entry-235968a253b3fd"></a>

### `draw_guides`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Рисует направляющие, если не ноль, это действует как логическое значение. Направляющая представляет собой горизонтальную линию, нарисованную внизу каждого элемента.

<a id="entry-10cf48e2772ae5"></a>

### `draw_relationship_lines`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Рисует линии отношений, если не ноль, это действует как логическое значение. Линии отношений рисуются в начале дочерних элементов, чтобы показать иерархию.

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное пространство между ячейками элементов. Также используется как поле в начале элемента, когда сворачивание отключено.

<a id="entry-f73b3ef631af80"></a>

### `icon_h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное расстояние между значком и текстом в ячейках элемента.

<a id="entry-d1083dd6a8371f"></a>

### `icon_max_width`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Максимально допустимая ширина значка в ячейках элемента. Это ограничение применяется поверх размера значка по умолчанию, но до значения, установленного с помощью `TreeItem.set_icon_max_width`. Высота регулируется в соответствии с соотношением значка.

<a id="entry-7260a539b57541"></a>

### `inner_item_margin_bottom`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Внутренний нижний край ячейки.

<a id="entry-f12cfafefa720b"></a>

### `inner_item_margin_left`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Внутренний левый край ячейки.

<a id="entry-8056833b4542e9"></a>

### `inner_item_margin_right`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Внутренний правый край ячейки.

<a id="entry-25e015ad1378f9"></a>

### `inner_item_margin_top`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Внутреннее верхнее поле ячейки.

<a id="entry-aea4e4256421c6"></a>

### `item_margin`

Категория темы `constant` · Тип `int` · По умолчанию `16`

Горизонтальное поле в начале элемента. Используется, когда для элемента включено сворачивание.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-49eb8e01ab7da2"></a>

### `parent_hl_line_margin`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Пространство между линиями родительских отношений для выбранного [TreeItem](type-TreeItem.md) и линиями отношений с его родственными элементами, которые не выбраны.

<a id="entry-b51ebc9bb6bd05"></a>

### `parent_hl_line_width`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Ширина линий связи между выбранным [TreeItem](type-TreeItem.md) и его родителями.

<a id="entry-dc0b82f1b0218f"></a>

### `relationship_line_width`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Ширина линий отношений по умолчанию.

<a id="entry-4ad183a080d14f"></a>

### `scroll_border`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Максимальное расстояние между курсором мыши и границей элемента управления, при котором будет срабатывать прокрутка границы при перетаскивании.

<a id="entry-c7ed38932ca3f8"></a>

### `scroll_speed`

Категория темы `constant` · Тип `int` · По умолчанию `12`

Скорость прокрутки границы.

<a id="entry-d6226e753b11f9"></a>

### `scrollbar_h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное разделение содержимого дерева и полосы прокрутки.

<a id="entry-ddc651babe51b6"></a>

### `scrollbar_margin_bottom`

Категория темы `constant` · Тип `int` · По умолчанию `-1`

Нижнее поле полос прокрутки. При отрицательном значении используется нижнее поле `panel`.

<a id="entry-34de867e5ad765"></a>

### `scrollbar_margin_left`

Категория темы `constant` · Тип `int` · По умолчанию `-1`

Левое поле горизонтальной полосы прокрутки. При отрицательном значении использует левое поле `panel`.

<a id="entry-62f9968f6fca9b"></a>

### `scrollbar_margin_right`

Категория темы `constant` · Тип `int` · По умолчанию `-1`

Правое поле полос прокрутки. При отрицательном значении использует правое поле `panel`.

<a id="entry-4efbb1320846a0"></a>

### `scrollbar_margin_top`

Категория темы `constant` · Тип `int` · По умолчанию `-1`

Верхнее поле вертикальной полосы прокрутки. При отрицательном значении использует верхнее поле `panel`.

<a id="entry-09d90bb63bba2e"></a>

### `scrollbar_v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Вертикальное разделение содержимого дерева и полосы прокрутки.

<a id="entry-efe3066e49da22"></a>

### `v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Вертикальный отступ внутри каждого элемента, т. е. расстояние между содержимым элемента и верхней/нижней границей.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md) текста элемента.

<a id="entry-78d110953d9758"></a>

### `title_button_font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md) текста кнопки заголовка.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста элемента.

<a id="entry-a20909d3976489"></a>

### `title_button_font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста кнопки заголовка.

<a id="entry-63b74fb59f5712"></a>

### `arrow`

Категория темы `icon` · Тип `Texture2D`

Значок стрелки, используемый, когда складной элемент не свёрнут.

<a id="entry-28330d11c5b23d"></a>

### `arrow_collapsed`

Категория темы `icon` · Тип `Texture2D`

Значок стрелки, используемый, когда складной элемент свёрнут (для макетов слева направо).

<a id="entry-067576197e0442"></a>

### `arrow_collapsed_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок стрелки, используемый, когда сворачиваемый элемент свёрнут (для макетов с направлением справа налево).

<a id="entry-be9ac534b115c9"></a>

### `checked`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда ячейка режима `TreeItem.CELL_MODE_CHECK` отмечена и доступна для редактирования (см. `TreeItem.set_editable`).

<a id="entry-9de105980e8c7a"></a>

### `checked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда ячейка режима `TreeItem.CELL_MODE_CHECK` отмечена и недоступна для редактирования (см. `TreeItem.set_editable`).

<a id="entry-cd45a4668447a4"></a>

### `indeterminate`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда ячейка режима `TreeItem.CELL_MODE_CHECK` неопределена и доступна для редактирования (см. `TreeItem.set_editable`).

<a id="entry-e423ef32387c69"></a>

### `indeterminate_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда ячейка режима `TreeItem.CELL_MODE_CHECK` неопределена и недоступна для редактирования (см. `TreeItem.set_editable`).

<a id="entry-f4a5674df565e6"></a>

### `scroll_hint`

Категория темы `icon` · Тип `Texture2D`

Индикатор, который будет отображаться, когда контент еще можно прокручивать. См. `scroll_hint_mode`.

<a id="entry-15aed649457ba9"></a>

### `select_arrow`

Категория темы `icon` · Тип `Texture2D`

Значок стрелки, отображаемый для ячейки режима `TreeItem.CELL_MODE_RANGE`.

<a id="entry-ec5a6b9bd25655"></a>

### `unchecked`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда ячейка режима `TreeItem.CELL_MODE_CHECK` не отмечена и доступна для редактирования (см. `TreeItem.set_editable`).

<a id="entry-5d187bc851faa0"></a>

### `unchecked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда ячейка режима `TreeItem.CELL_MODE_CHECK` не отмечена и недоступна для редактирования (см. `TreeItem.set_editable`).

<a id="entry-2e869d10fd120a"></a>

### `updown`

Категория темы `icon` · Тип `Texture2D`

Значок стрелки вверх-вниз, отображаемый для ячейки режима `TreeItem.CELL_MODE_RANGE`.

<a id="entry-eb4465ec261b05"></a>

### `button_hover`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при наведении курсора на кнопку в дереве.

<a id="entry-104245b8ee53cd"></a>

### `button_pressed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при нажатии кнопки в дереве.

<a id="entry-7ebeb05e964401"></a>

### `cursor`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется для курсора, когда фокус находится на [Tree](type-Tree.md).

<a id="entry-fc991d004e051a"></a>

### `cursor_unfocused`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется для курсора, когда [Tree](type-Tree.md) не находится в фокусе.

<a id="entry-3a7fa6249861c4"></a>

### `custom_button`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) по умолчанию для ячейки режима `TreeItem.CELL_MODE_CUSTOM`, когда кнопка включена с помощью `TreeItem.set_custom_as_button`.

<a id="entry-605d15bdedae57"></a>

### `custom_button_hover`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для ячейки кнопки режима `TreeItem.CELL_MODE_CUSTOM` при наведении на нее курсора.

<a id="entry-671f095638907a"></a>

### `custom_button_pressed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для ячейки кнопки режима `TreeItem.CELL_MODE_CUSTOM` при нажатии.

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

Сфокусированный стиль для [Tree](type-Tree.md), нарисованного поверх всего.

<a id="entry-64a29e036edcc6"></a>

### `hovered`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для элемента, на который наведен курсор, но который не выбран.

<a id="entry-990f5343d40253"></a>

### `hovered_dimmed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для элемента, на который наведен курсор, в то время как кнопка того же элемента наводится курсором в то же время.

<a id="entry-f47b21955714f8"></a>

### `hovered_selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для наведенных и выбранных элементов, используется, когда [Tree](type-Tree.md) не находится в фокусе.

<a id="entry-a3b91e644646db"></a>

### `hovered_selected_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для наведенных и выбранных элементов, используется, когда фокус находится на [Tree](type-Tree.md).

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Стиль фона для [Tree](type-Tree.md).

<a id="entry-c1fac8820f75c2"></a>

### `selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для выбранных элементов, используется, когда [Tree](type-Tree.md) не находится в фокусе.

<a id="entry-2a53334acc64d7"></a>

### `selected_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для выбранных элементов, используется, когда фокус находится на [Tree](type-Tree.md).

<a id="entry-fa5d6d765b7704"></a>

### `title_button_hover`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при наведении курсора на кнопку заголовка.

<a id="entry-adb25e711d71ba"></a>

### `title_button_normal`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) по умолчанию для кнопки заголовка.

<a id="entry-ac9e14d8e84943"></a>

### `title_button_pressed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при нажатии кнопки заголовка.

## Сигналы

<a id="entry-165c7d20936b00"></a>

### `button_clicked(item: TreeItem, column: int, id: int, mouse_button_index: int)`

Вызывается при нажатии кнопки на дереве (см. `TreeItem.add_button`).

<a id="entry-2367d6095d4ab7"></a>

### `cell_selected()`

Выдается при выборе ячейки.

<a id="entry-464399a2f1d3f6"></a>

### `check_propagated_to_item(item: TreeItem, column: int)`

Вызывается при вызове `TreeItem.propagate_check`. Подключитесь к этому сигналу для обработки элементов, затронутых вызовом `TreeItem.propagate_check`. Порядок обработки затронутых элементов следующий: элемент, вызвавший метод, дочерние элементы этого элемента и, наконец, родительские элементы этого элемента.

<a id="entry-0dd6ca11388c58"></a>

### `column_title_clicked(column: int, mouse_button_index: int)`

Вызывается при щелчке по заголовку столбца с помощью `MOUSE_BUTTON_LEFT` или `MOUSE_BUTTON_RIGHT`.

<a id="entry-fee9b0efab82fa"></a>

### `custom_item_clicked(mouse_button_index: int)`

Вызывается при щелчке кнопкой мыши по элементу с `TreeItem.CELL_MODE_CUSTOM`.

<a id="entry-3046449675d30e"></a>

### `custom_popup_edited(arrow_clicked: bool)`

Вызывается при щелчке по ячейке с `TreeItem.CELL_MODE_CUSTOM` для редактирования.

<a id="entry-72135220ae1f9a"></a>

### `empty_clicked(click_position: Vector2, mouse_button_index: int)`

Вызывается при щелчке кнопкой мыши в пустом месте дерева.

<a id="entry-14c680a85ae5af"></a>

### `item_activated()`

Вызывается при двойном щелчке по элементу или выборе с помощью события ввода `ui_accept` (например, с помощью `Enter` или `Space` на клавиатуре).

<a id="entry-933dc8cc18091c"></a>

### `item_collapsed(item: TreeItem)`

Вызывается при развёртывании или свёртывании элемента путём нажатия на стрелку сворачивания или посредством кода.
**Примечание:** Несмотря на название, этот сигнал также генерируется при развёртывании элемента.

<a id="entry-721e55fe3b4a58"></a>

### `item_edited()`

[tree.cpp, строка 5652](../source/scene/a0ddb8fe56d1d0.html#f230)

Выдается при редактировании элемента.

<a id="entry-1d0a6296effc6a"></a>

### `item_icon_double_clicked()`

Вызывается при двойном щелчке по значку элемента. Для сигнала, который вызывается при двойном щелчке по любой части элемента, см. `item_activated`.

<a id="entry-2b09920a27a08c"></a>

### `item_mouse_selected(mouse_position: Vector2, mouse_button_index: int)`

Вызывается при выборе элемента кнопкой мыши.

<a id="entry-18c7a05f01a912"></a>

### `item_selected()`

[tree.cpp, строка 5684](../source/scene/a0ddb8fe56d1d0.html#f232)

Выдается при выборе элемента.

<a id="entry-03b6e3f2925d7a"></a>

### `multi_selected(item: TreeItem, column: int, selected: bool)`

Выдается вместо `item_selected`, если `select_mode` установлен на `SELECT_MULTI`.

<a id="entry-b79fa6e3952c6c"></a>

### `nothing_selected()`

Генерируется, когда щелчок левой кнопкой мыши не приводит к выбору какого-либо элемента.

## Константы и перечисления

<a id="entry-0fe4786fa7a73f"></a>

### `SELECT_SINGLE`

Значение `0` · Перечисление `SelectMode`

Позволяет выбирать одну ячейку за раз. С точки зрения элементов, разрешено выбирать только один элемент. И в выбранном элементе выбран только один столбец.
Курсор фокуса всегда скрыт в этом режиме, но он располагается на текущем выборе, делая текущий выбранный элемент текущим сфокусированным элементом.

<a id="entry-0bbb566d1518c2"></a>

### `SELECT_ROW`

Значение `1` · Перечисление `SelectMode`

Позволяет выбирать одну строку за раз. С точки зрения элементов, разрешено выбирать только один элемент. И все столбцы выбираются в выбранном элементе.
Курсор фокуса всегда скрыт в этом режиме, но он располагается в первом столбце текущего выбора, делая текущий выбранный элемент текущим сфокусированным элементом.

<a id="entry-5bbcb527193697"></a>

### `SELECT_MULTI`

Значение `2` · Перечисление `SelectMode`

Позволяет выбирать несколько ячеек одновременно. С точки зрения элементов, допускается выбор нескольких элементов. И в каждом выбранном элементе может быть выбрано несколько столбцов.
Курсор фокуса виден в этом режиме, элемент или столбец под курсором не обязательно выбран.

<a id="entry-8ba7e1647a67b5"></a>

### `DROP_MODE_DISABLED`

Значение `0` · Перечисление `DropModeFlags`

Отключает все разделы сброса.
**Примечание:** Это флаг по умолчанию, он не действует в сочетании с другими флагами.

<a id="entry-73e44ea72f1ba3"></a>

### `DROP_MODE_ON_ITEM`

Значение `1` · Перечисление `DropModeFlags`

Включает раздел сброса «на элементе». Этот раздел охватывает весь элемент.
В сочетании с `DROP_MODE_INBETWEEN` этот раздел уменьшается по высоте вдвое и остаётся центрированным по вертикали.

<a id="entry-249539ea2cc416"></a>

### `DROP_MODE_INBETWEEN`

Значение `2` · Перечисление `DropModeFlags`

Включает разделы сброса «над элементом» и «под элементом». Раздел «над элементом» охватывает верхнюю половину элемента, а раздел «под элементом» охватывает нижнюю половину и расширяется вниз слева от любых дочерних элементов.
В сочетании с `DROP_MODE_ON_ITEM` эти разделы уменьшаются по высоте вдвое и остаются сверху и снизу соответственно.

<a id="entry-8e5971431bbb4a"></a>

### `SCROLL_HINT_MODE_DISABLED`

Значение `0` · Перечисление `ScrollHintMode`

Подсказки при прокрутке никогда не будут отображаться.

<a id="entry-f9592bb77d97ee"></a>

### `SCROLL_HINT_MODE_BOTH`

Значение `1` · Перечисление `ScrollHintMode`

Подсказки при прокрутке будут отображаться вверху и внизу.

<a id="entry-f59e234e4e24d6"></a>

### `SCROLL_HINT_MODE_TOP`

Значение `2` · Перечисление `ScrollHintMode`

Будет отображаться только подсказка прокрутки вверху.

<a id="entry-a79634360388f0"></a>

### `SCROLL_HINT_MODE_BOTTOM`

Значение `3` · Перечисление `ScrollHintMode`

Будет отображаться только подсказка прокрутки внизу экрана.

## Дополнительные методы в дампе Windows

<a id="entry-323e69d27cdf0d"></a>

### `set_hide_root(enable: bool) → void`

[tree.cpp, строка 5807](../source/scene/a0ddb8fe56d1d0.html#f240)

Записывает значение свойства `hide_root`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9441b30f76024c"></a>

### `is_root_hidden() → bool`

[tree.cpp, строка 5818](../source/scene/a0ddb8fe56d1d0.html#f241)

Возвращает значение свойства `hide_root`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1af5b96ca08ec"></a>

### `set_select_mode(mode: enum::Tree.SelectMode) → void`

[tree.cpp, строка 5743](../source/scene/a0ddb8fe56d1d0.html#f235)

Записывает значение свойства `select_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ec55bb29776976"></a>

### `get_select_mode() → enum::Tree.SelectMode`

[tree.cpp, строка 5747](../source/scene/a0ddb8fe56d1d0.html#f236)

Возвращает значение свойства `select_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-37d55ebdd942d6"></a>

### `set_columns(amount: int) → void`

[tree.cpp, строка 6055](../source/scene/a0ddb8fe56d1d0.html#f258)

Записывает значение свойства `columns`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a69eb9d3035de0"></a>

### `get_columns() → int`

[tree.cpp, строка 6082](../source/scene/a0ddb8fe56d1d0.html#f259)

Возвращает значение свойства `columns`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35d0575faf5c2c"></a>

### `set_column_titles_visible(visible: bool) → void`

[tree.cpp, строка 6289](../source/scene/a0ddb8fe56d1d0.html#f266)

Записывает значение свойства `column_titles_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f43b0def54bca"></a>

### `are_column_titles_visible() → bool`

[tree.cpp, строка 6300](../source/scene/a0ddb8fe56d1d0.html#f267)

Возвращает значение свойства `column_titles_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-307f6db47ff4ce"></a>

### `set_h_scroll_enabled(h_scroll: bool) → void`

[tree.cpp, строка 6430](../source/scene/a0ddb8fe56d1d0.html#f280)

Записывает значение свойства `scroll_horizontal_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7da248eec8bd01"></a>

### `is_h_scroll_enabled() → bool`

[tree.cpp, строка 6439](../source/scene/a0ddb8fe56d1d0.html#f281)

Возвращает значение свойства `scroll_horizontal_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eceddbfd01feb2"></a>

### `set_v_scroll_enabled(h_scroll: bool) → void`

[tree.cpp, строка 6443](../source/scene/a0ddb8fe56d1d0.html#f282)

Записывает значение свойства `scroll_vertical_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-79cf6502e673f9"></a>

### `is_v_scroll_enabled() → bool`

[tree.cpp, строка 6452](../source/scene/a0ddb8fe56d1d0.html#f283)

Возвращает значение свойства `scroll_vertical_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ac4e95f7b3a3f1"></a>

### `set_scroll_hint_mode(scroll_hint_mode: enum::Tree.ScrollHintMode) → void`

[tree.cpp, строка 6456](../source/scene/a0ddb8fe56d1d0.html#f284)

Записывает значение свойства `scroll_hint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ae9339f16cf1b"></a>

### `get_scroll_hint_mode() → enum::Tree.ScrollHintMode`

[tree.cpp, строка 6465](../source/scene/a0ddb8fe56d1d0.html#f285)

Возвращает значение свойства `scroll_hint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53ee260daca8ac"></a>

### `set_tile_scroll_hint(tile_scroll_hint: bool) → void`

[tree.cpp, строка 6469](../source/scene/a0ddb8fe56d1d0.html#f286)

Записывает значение свойства `tile_scroll_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-50269f3ac9e3b2"></a>

### `is_scroll_hint_tiled() → bool`

[tree.cpp, строка 6478](../source/scene/a0ddb8fe56d1d0.html#f287)

Возвращает значение свойства `tile_scroll_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2115a58f834ad9"></a>

### `set_hide_folding(hide: bool) → void`

[tree.cpp, строка 7121](../source/scene/a0ddb8fe56d1d0.html#f305)

Записывает значение свойства `hide_folding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fd59d5453d1e47"></a>

### `is_folding_hidden() → bool`

[tree.cpp, строка 7130](../source/scene/a0ddb8fe56d1d0.html#f306)

Возвращает значение свойства `hide_folding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b37b5a4dbcc74a"></a>

### `set_enable_recursive_folding(enable: bool) → void`

[tree.cpp, строка 7134](../source/scene/a0ddb8fe56d1d0.html#f307)

Записывает значение свойства `enable_recursive_folding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe91b81fa37374"></a>

### `is_recursive_folding_enabled() → bool`

[tree.cpp, строка 7138](../source/scene/a0ddb8fe56d1d0.html#f308)

Возвращает значение свойства `enable_recursive_folding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9d934af0211b72"></a>

### `set_enable_drag_unfolding(enable: bool) → void`

[tree.cpp, строка 7142](../source/scene/a0ddb8fe56d1d0.html#f309)

Записывает значение свойства `enable_drag_unfolding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-57b931a00fbfa1"></a>

### `is_drag_unfolding_enabled() → bool`

[tree.cpp, строка 7153](../source/scene/a0ddb8fe56d1d0.html#f310)

Возвращает значение свойства `enable_drag_unfolding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b01bd22130fff"></a>

### `set_drop_mode_flags(flags: int) → void`

[tree.cpp, строка 7157](../source/scene/a0ddb8fe56d1d0.html#f311)

Записывает значение свойства `drop_mode_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-066e2437175fac"></a>

### `get_drop_mode_flags() → int`

[tree.cpp, строка 7169](../source/scene/a0ddb8fe56d1d0.html#f312)

Возвращает значение свойства `drop_mode_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8f437650e41946"></a>

### `set_allow_rmb_select(allow: bool) → void`

[tree.cpp, строка 7181](../source/scene/a0ddb8fe56d1d0.html#f315)

Записывает значение свойства `allow_rmb_select`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bc1a002aa158c"></a>

### `get_allow_rmb_select() → bool`

[tree.cpp, строка 7185](../source/scene/a0ddb8fe56d1d0.html#f316)

Возвращает значение свойства `allow_rmb_select`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bac16edae5e7e4"></a>

### `set_allow_reselect(allow: bool) → void`

[tree.cpp, строка 7189](../source/scene/a0ddb8fe56d1d0.html#f317)

Записывает значение свойства `allow_reselect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a57db6a03a94f7"></a>

### `get_allow_reselect() → bool`

[tree.cpp, строка 7193](../source/scene/a0ddb8fe56d1d0.html#f318)

Возвращает значение свойства `allow_reselect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1185145f78866"></a>

### `set_allow_search(allow: bool) → void`

[tree.cpp, строка 7197](../source/scene/a0ddb8fe56d1d0.html#f319)

Записывает значение свойства `allow_search`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-33c2b46e46a2e8"></a>

### `get_allow_search() → bool`

[tree.cpp, строка 7201](../source/scene/a0ddb8fe56d1d0.html#f320)

Возвращает значение свойства `allow_search`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f820ecb2cfcc06"></a>

### `set_auto_tooltip(enable: bool) → void`

[tree.cpp, строка 7205](../source/scene/a0ddb8fe56d1d0.html#f321)

Записывает значение свойства `auto_tooltip`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-675721cc8d8db7"></a>

### `is_auto_tooltip_enabled() → bool`

[tree.cpp, строка 7209](../source/scene/a0ddb8fe56d1d0.html#f322)

Возвращает значение свойства `auto_tooltip`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/gui/tree.cpp](../source/scene/a0ddb8fe56d1d0.html)
- [scene/gui/tree.h](../source/scene/bb61d960a34043.html)
