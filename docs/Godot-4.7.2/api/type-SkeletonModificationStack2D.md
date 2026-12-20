# SkeletonModificationStack2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModificationStack2D.xml)

Ресурс, содержащий стек [SkeletonModification2D](type-SkeletonModification2D.md).

Этот ресурс используется Скелетом и содержит стек [SkeletonModification2D](type-SkeletonModification2D.md).
Он управляет порядком модификаций и тем, как они применяются. Порядок модификаций особенно важен для настроек IK всего тела, так как вам нужно выполнить модификации в правильном порядке, чтобы получить желаемые результаты. Например, вы хотите выполнить модификацию позвоночника *перед* руками гуманоидного скелета.
Этот ресурс также управляет тем, насколько сильно все модификации применяются к [Skeleton2D](type-Skeleton2D.md).

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e2fd694b6db794"></a>

### `add_modification(modification: SkeletonModification2D) → void`

[skeleton_modification_stack_2d.cpp, строка 164](../source/scene/c2d468a4c7cb09.html#f9)

Добавляет переданный [SkeletonModification2D](type-SkeletonModification2D.md) в стек.

<a id="entry-b351571fd62404"></a>

### `delete_modification(mod_idx: int) → void`

[skeleton_modification_stack_2d.cpp, строка 175](../source/scene/c2d468a4c7cb09.html#f10)

Удаляет [SkeletonModification2D](type-SkeletonModification2D.md) в позиции индекса `mod_idx`, если он существует.

<a id="entry-0871e0fa0292db"></a>

### `enable_all_modifications(enabled: bool) → void`

[skeleton_modification_stack_2d.cpp, строка 150](../source/scene/c2d468a4c7cb09.html#f7)

Включает все [SkeletonModification2D](type-SkeletonModification2D.md) в стеке.

<a id="entry-3c9479dae9d07f"></a>

### `execute(delta: float, execution_mode: int) → void`

[skeleton_modification_stack_2d.cpp, строка 91](../source/scene/c2d468a4c7cb09.html#f4)

Выполняет все [SkeletonModification2D](type-SkeletonModification2D.md) в стеке, которые используют тот же режим выполнения, что и переданный `execution_mode`, начиная с индекса `0` до `modification_count`.
**Примечание:** Порядок модификаций может иметь значение в зависимости от модификаций. Например, модификации позвоночника должны выполняться до модификаций рук, чтобы получить правильные результаты.

<a id="entry-355764cccccbf7"></a>

### `get_is_setup() → bool`

[skeleton_modification_stack_2d.cpp, строка 221](../source/scene/c2d468a4c7cb09.html#f16)

Модификаторы `const`

Возвращает логическое значение, указывающее, настроен ли стек модификации и может ли он быть выполнен.

<a id="entry-87f83b58858b8a"></a>

### `get_modification(mod_idx: int) → SkeletonModification2D`

[skeleton_modification_stack_2d.cpp, строка 159](../source/scene/c2d468a4c7cb09.html#f8)

Модификаторы `const`

Возвращает [SkeletonModification2D](type-SkeletonModification2D.md) по переданному индексу `mod_idx`.

<a id="entry-08085390925bfa"></a>

### `get_skeleton() → Skeleton2D`

[skeleton_modification_stack_2d.cpp, строка 217](../source/scene/c2d468a4c7cb09.html#f15)

Модификаторы `const`

Возвращает узел [Skeleton2D](type-Skeleton2D.md), к которому привязан SkeletonModificationStack2D.

<a id="entry-a0231780815463"></a>

### `set_modification(mod_idx: int, modification: SkeletonModification2D) → void`

[skeleton_modification_stack_2d.cpp, строка 184](../source/scene/c2d468a4c7cb09.html#f11)

Устанавливает модификацию в `mod_idx` на переданную модификацию `modification`.

<a id="entry-e513ad71b9b819"></a>

### `setup() → void`

[skeleton_modification_stack_2d.cpp, строка 68](../source/scene/c2d468a4c7cb09.html#f3)

Настраивает стек модификации, чтобы он мог выполняться. Эта функция должна вызываться [Skeleton2D](type-Skeleton2D.md) и не должна вызываться вручную, если вы не знаете, что делаете.

## Свойства

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `get_enabled` · По умолчанию `false`

Если `true`, то будут вызваны модификации в стеке. Это обрабатывается автоматически через узел [Skeleton2D](type-Skeleton2D.md).

<a id="entry-b100be97ed5eca"></a>

### `modification_count`

Тип `int` · Запись `set_modification_count` · Чтение `get_modification_count` · По умолчанию `0`

Количество модификаций в стеке.

<a id="entry-76beacb696e65b"></a>

### `strength`

Тип `float` · Запись `set_strength` · Чтение `get_strength` · По умолчанию `1.0`

Сила интерполяции модификаций в стеке. Значение `0` сделает так, что модификации не будут применены, сила `0.5` будет применена наполовину, а сила `1` позволит модификациям быть примененными полностью и переопределить позы [Skeleton2D](type-Skeleton2D.md) [Bone2D](type-Bone2D.md).

## Дополнительные методы в дампе Windows

<a id="entry-6033504a38c5ad"></a>

### `set_modification_count(count: int) → void`

[skeleton_modification_stack_2d.cpp, строка 199](../source/scene/c2d468a4c7cb09.html#f12)

Записывает значение свойства `modification_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e6599f119fa72"></a>

### `get_modification_count() → int`

[skeleton_modification_stack_2d.cpp, строка 209](../source/scene/c2d468a4c7cb09.html#f13)

Возвращает значение свойства `modification_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[skeleton_modification_stack_2d.cpp, строка 225](../source/scene/c2d468a4c7cb09.html#f17)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c0b0d1ea170c2"></a>

### `get_enabled() → bool`

[skeleton_modification_stack_2d.cpp, строка 229](../source/scene/c2d468a4c7cb09.html#f18)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98d568777dd846"></a>

### `set_strength(strength: float) → void`

[skeleton_modification_stack_2d.cpp, строка 233](../source/scene/c2d468a4c7cb09.html#f19)

Записывает значение свойства `strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47dbafe4245477"></a>

### `get_strength() → float`

[skeleton_modification_stack_2d.cpp, строка 239](../source/scene/c2d468a4c7cb09.html#f20)

Возвращает значение свойства `strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_stack_2d.cpp](../source/scene/c2d468a4c7cb09.html)
