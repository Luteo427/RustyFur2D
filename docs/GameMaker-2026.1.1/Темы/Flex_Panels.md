# Flex Panels

[Все разделы](../Темы.md)

<a id="p-6f1c24531bbb"></a>

## Flex Panels

В этом разделе подробно описывается использование функций работы Flex Group, которые помогают создавать блочные схемы, обрабатывая все логические расчеты, касающиеся места размещения БУ и их поведения.

Разделы страницы — Overview, How To Create Layouts, Using Layout Data, Layout Examples, Layout Code, Flex Panel Preview, Containing Block.

Функциональная функция Flex Group использует библиотеку Йога.

В этом разделе содержатся следующие страницы:

Вы можете использовать эти функции для создания схем, состоящих из узлов.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Flex_Panels.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Flex_Panels.htm)

<a id="p-b22fa5c0b2e1"></a>

## Flex Panel Struct Members

Создавая новый узел Flex Group с использованием flexpanel_create_node, вы можете пройти struct, содержащий информацию о узле и его детях, или строки, содержащей JSON для тех же данных. Например:

Разделы страницы — UI Layer Properties, Property List, Basic Properties, Name, Data, Nodes, Styling Properties, Width and Height, Min/Max Width and Height, Aspect Ratio, Insets, Position Type, Margin, Padding, Border, Gap, Layout Direction, Flex Direction, Flex Wrap, Flex Basis, Flex Grow, Flex Shrink, Flex, Justify Content, Align Items, Align Self, Align Content, Display, Layer Elements, Clip Content.

Это определяет корневой узел с детскими узлами, расположенными внутри него (и далее детские узлы в детских узлах).

Система Flex Gall используется для UI Systems в Room Editor.

Свойства, которые вы можете определить в строке struct или JSON, перечислены ниже.

Каждая собственность также имеет функции GML для установки и получения этой собственности для узла. Однако типы значений, которые принимает функция stemter, могут отличаться от типа стоимости, которую вы можете дать в struct/JSON.

Структурная собственность: название Функции: flexpanel_node_set_name, flexpanel_node_get_name

Функция данных: flexpanel_node_get_data

Структурная собственность: узлы Функции: flexpanel_node_insert_child, flexpanel_node_remove_child, flexpanel_node_remove_all_children, flexpanel_node_get_child

ПРИМЕЧАНИЕ Вы также можете обратиться к стилевой документации Йоги для информации, помимо того, что описывается на этой странице.

Функции: flexpanel_node_style_set_width, flexpanel_node_style_set_height, flexpanel_node_style_get_width, flexpanel_node_style_get_height

Свойства струк: минВидт, максВидт, минХайт, максХайт: flexpanel_node_style_set_min_width, flexpanel_node_style_set_max_width, flexpanel_node_style_set_min_height, flexpanel_node_style_set_max_height, flexpanel_node_style_get_min_width, flexpanel_node_style_get_max_width, flexpanel_node_style_get_min_height, flexpanel_node_style_get_max_height

Структурная собственность: аспект Ratio Функции: flexpanel_node_style_set_aspect_ratio, flexpanel_node_style_get_aspect_ratio

Структурные свойства: левая, правая, верхняя, нижняя, начало, концы функции: flexpanel_node_style_set_position, flexpanel_node_style_get_position

Характеристики конструкции: положение, функции типа: flexpanel_node_style_set_position_type, flexpanel_node_style_get_position_type

Сложные свойства: наценка, натяжение Внутренняя линия, натяжение LainLeft, нагрудная правая полоса, навигатор, налоб-боттом, натяжная стенкаStart, маржаEnd, навесная Horizontal, натяжные функции: flexpanel_node_style_set_margin, flexpanel_node_style_get_margin

Сложные свойства: прокладка, подкладка, подкладка прав, подкладка правых, подкладка подкладок, подкладка ботта, подкладка пластикового столба, подкладка под пластырь, подкладка горизонталь, подкладка вертических функций: flexpanel_node_style_set_padding, flexpanel_node_style_get_padding

Структурные свойства: граница, пограничный Left, пограничный прав, пограничный Top, пограничный Боттом, пограничный Start, пограничный End, пограничный Горизонталь, пограничный Vertical функции: flexpanel_node_style_set_border, flexpanel_node_style_get_border

Сложные свойства: разрыв, ляпRow, дырка Колумны Функции: флекс-группа_node_stay_set_gap, flex панель_node_stay_get_gap

Функции: flexpanel_node_style_set_direction, flexpanel_node_style_get_direction

Структурные свойства: функции флексдирекции: flexpanel_node_style_set_flex_direction, flexpanel_node_style_get_flex_direction

Структурные свойства: функции FlexWrap: flexpanel_node_style_set_flex_wrap, flexpanel_node_style_get_flex_wrap

Сложные свойства: функции FlexBasis: flexpanel_node_style_set_flex_basis, flexpanel_node_style_get_flex_basis

Структурные свойства: функции FlexGrow: flexpanel_node_style_set_flex_grow, flexpanel_node_style_get_flex_grow

Структурные свойства: функции флекскринкса: flexpanel_node_style_set_flex_shrink, flexpanel_node_style_get_flex_shrink

Структурные свойства: функции гибкого режима: flexpanel_node_style_set_flex, flexpanel_node_style_get_flex

Структурные свойства: обоснование Конструктивных функций: flexpanel_node_style_set_justify_content, flexpanel_node_style_get_justify_content

Функции: flexpanel_node_style_set_align_items, flexpanel_node_style_get_align_items

Структурные свойства: привести в соответствие самостоятельные функции: flexpanel_node_style_set_align_self, flexpanel_node_style_get_align_self

Сложные свойства: гармонизация функций: flexpanel_node_style_set_align_content, flexpanel_node_style_get_align_content

Функции отображения: flexpanel_node_style_set_display, flexpanel_node_style_get_display

Примечание Перечисленные ниже переменные являются только считываемыми.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Flex_Panels_Styling.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Flex_Panels_Styling.htm)

<a id="p-e19bfa518a0f"></a>

## flexpanel_node_style_get_align_content

Эта функция возвращает конвергенцию Константного свойства данного Flex Group Node.

[Сигнатура и параметры flexpanel_node_style_get_align_content](../API/Flex_Panels.md#flexpanel_node_style_get_align_content)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_content.htm)

<a id="p-29f6fb5d02c6"></a>

## flexpanel_node_style_get_align_items

Эта функция возвращает гармонизированное имущество данного узла Flex Goard.

[Сигнатура и параметры flexpanel_node_style_get_align_items](../API/Flex_Panels.md#flexpanel_node_style_get_align_items)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_items.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_items.htm)

<a id="p-681cb472ce51"></a>

## flexpanel_node_style_get_align_self

Эта функция возвращает гармонизированную собственность данного узла Flex Group.

[Сигнатура и параметры flexpanel_node_style_get_align_self](../API/Flex_Panels.md#flexpanel_node_style_get_align_self)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_align_self.htm)

<a id="p-87f91e9e6c38"></a>

## flexpanel_node_style_get_aspect_ratio

Эта функция возвращает элемент Ratio-имущество данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_aspect_ratio](../API/Flex_Panels.md#flexpanel_node_style_get_aspect_ratio)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_aspect_ratio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_aspect_ratio.htm)

<a id="p-965ca8a7420e"></a>

## flexpanel_node_style_get_border

Эта функция возвращает границу для данного края (поясов) Flex GTOD.

[Сигнатура и параметры flexpanel_node_style_get_border](../API/Flex_Panels.md#flexpanel_node_style_get_border)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_border.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_border.htm)

<a id="p-53d891e10f67"></a>

## flexpanel_node_style_get_direction

Эта функция возвращает свойства направления данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_direction](../API/Flex_Panels.md#flexpanel_node_style_get_direction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_direction.htm)

<a id="p-cf5918abb492"></a>

## flexpanel_node_style_get_display

Эта функция возвращает свойства дисплея данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_display](../API/Flex_Panels.md#flexpanel_node_style_get_display)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_display.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_display.htm)

<a id="p-3860525b479b"></a>

## flexpanel_node_style_get_flex

Эта функция возвращает гибкое состояние данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_flex](../API/Flex_Panels.md#flexpanel_node_style_get_flex)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex.htm)

<a id="p-f5da83e6d638"></a>

## flexpanel_node_style_get_flex_basis

Эта функция возвращает собственность FlexBasis данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_flex_basis](../API/Flex_Panels.md#flexpanel_node_style_get_flex_basis)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_basis.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_basis.htm)

<a id="p-3efa4c18c5d8"></a>

## flexpanel_node_style_get_flex_direction

Эта функция возвращает Свойство FlexDirection данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_flex_direction](../API/Flex_Panels.md#flexpanel_node_style_get_flex_direction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_direction.htm)

<a id="p-d8228b258311"></a>

## flexpanel_node_style_get_flex_grow

Эта функция возвращает Свойство FlexGrow данного Flex Grow узла.

[Сигнатура и параметры flexpanel_node_style_get_flex_grow](../API/Flex_Panels.md#flexpanel_node_style_get_flex_grow)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_grow.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_grow.htm)

<a id="p-bfd9e16fe842"></a>

## flexpanel_node_style_get_flex_shrink

Эта функция возвращает флекссернковое имущество данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_flex_shrink](../API/Flex_Panels.md#flexpanel_node_style_get_flex_shrink)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_shrink.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_shrink.htm)

<a id="p-8b25d7c66ab3"></a>

## flexpanel_node_style_get_flex_wrap

Эта функция возвращает свойства FlexWrap данного Flex Group узла.

[Сигнатура и параметры flexpanel_node_style_get_flex_wrap](../API/Flex_Panels.md#flexpanel_node_style_get_flex_wrap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_flex_wrap.htm)

<a id="p-10b0e171bc86"></a>

## flexpanel_node_style_get_gap

Эта функция возвращает проем данного Flex% 1 для указанного(ых) стока(ей).

[Сигнатура и параметры flexpanel_node_style_get_gap](../API/Flex_Panels.md#flexpanel_node_style_get_gap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_gap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_gap.htm)

<a id="p-13fccf163885"></a>

## flexpanel_node_style_get_height

Эта функция возвращает значение высоты данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_height](../API/Flex_Panels.md#flexpanel_node_style_get_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_height.htm)

<a id="p-a9c4609add70"></a>

## flexpanel_node_style_get_justify_content

Эта функция возвращает обосновывающее имущество данного узла Flex Group.

[Сигнатура и параметры flexpanel_node_style_get_justify_content](../API/Flex_Panels.md#flexpanel_node_style_get_justify_content)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_justify_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_justify_content.htm)

<a id="p-89ffc8015b1f"></a>

## flexpanel_node_style_get_margin

Эта функция возвращает предел для данного края (поясненных краев) Flex Pall Node.

[Сигнатура и параметры flexpanel_node_style_get_margin](../API/Flex_Panels.md#flexpanel_node_style_get_margin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_margin.htm)

<a id="p-cee4b8050eef"></a>

## flexpanel_node_style_get_max_height

Эта функция возвращает maxH8-наименование данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_max_height](../API/Flex_Panels.md#flexpanel_node_style_get_max_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_height.htm)

<a id="p-58b7bb119437"></a>

## flexpanel_node_style_get_max_width

Эта функция возвращает maxWidth-находящееся в данном Flex Goard узле.

[Сигнатура и параметры flexpanel_node_style_get_max_width](../API/Flex_Panels.md#flexpanel_node_style_get_max_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_max_width.htm)

<a id="p-82f53ee05aaf"></a>

## flexpanel_node_style_get_min_height

Эта функция возвращает мини-H8-находку данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_min_height](../API/Flex_Panels.md#flexpanel_node_style_get_min_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_height.htm)

<a id="p-86501b8bc5ea"></a>

## flexpanel_node_style_get_min_width

Эта функция возвращает минВидт-находку данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_min_width](../API/Flex_Panels.md#flexpanel_node_style_get_min_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_min_width.htm)

<a id="p-27a3b0bd7003"></a>

## flexpanel_node_style_get_padding

Эта функция возвращает патрубок для данного края (поясненных краев) Flex Telect Node.

[Сигнатура и параметры flexpanel_node_style_get_padding](../API/Flex_Panels.md#flexpanel_node_style_get_padding)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_padding.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_padding.htm)

<a id="p-ae06c128379e"></a>

## flexpanel_node_style_get_position

Эта функция возвращает введённое положение для данного края Flex Place Node.

[Сигнатура и параметры flexpanel_node_style_get_position](../API/Flex_Panels.md#flexpanel_node_style_get_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position.htm)

<a id="p-a3426149903b"></a>

## flexpanel_node_style_get_position_type

Эта функция возвращает позиционное значение данного Flex Goard Node.

[Сигнатура и параметры flexpanel_node_style_get_position_type](../API/Flex_Panels.md#flexpanel_node_style_get_position_type)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_position_type.htm)

<a id="p-74bd7a8c7760"></a>

## flexpanel_node_style_get_width

Эта функция возвращает значение ширины данного Flex Place узла.

[Сигнатура и параметры flexpanel_node_style_get_width](../API/Flex_Panels.md#flexpanel_node_style_get_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_get_width.htm)

<a id="p-6f2da5530cf2"></a>

## flexpanel_node_style_set_align_content

Эта функция устанавливает конвергентное состояние данного узла Flex. Вы можете пройти один из следующих членов Flex Convention Constent:

[Сигнатура и параметры flexpanel_node_style_set_align_content](../API/Flex_Panels.md#flexpanel_node_style_set_align_content)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_content.htm)

<a id="p-5868955b3bd3"></a>

## flexpanel_node_style_set_align_items

Эта функция определяет гармонизирующее соединение данного узла Flex Group. Она может быть одним из следующих членов Flex Group Convention Constent:

[Сигнатура и параметры flexpanel_node_style_set_align_items](../API/Flex_Panels.md#flexpanel_node_style_set_align_items)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_items.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_items.htm)

<a id="p-9946d671946d"></a>

## flexpanel_node_style_set_align_self

Эта функция устанавливает гармонизированную собственность данного узла Flex Group. Вы можете пройти через одного из следующих членов Flex Convention Constent:

[Сигнатура и параметры flexpanel_node_style_set_align_self](../API/Flex_Panels.md#flexpanel_node_style_set_align_self)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_align_self.htm)

<a id="p-197e596f724f"></a>

## flexpanel_node_style_set_aspect_ratio

Эта функция определяет аспект &amp;quot; Ratio &amp;quot; в качестве объекта данного Flex Goal Node.

[Сигнатура и параметры flexpanel_node_style_set_aspect_ratio](../API/Flex_Panels.md#flexpanel_node_style_set_aspect_ratio)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_aspect_ratio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_aspect_ratio.htm)

<a id="p-bb6e14ef9040"></a>

## flexpanel_node_style_set_border

Эта функция устанавливает границу для данного края (поясов) Flex Telect Node.

[Сигнатура и параметры flexpanel_node_style_set_border](../API/Flex_Panels.md#flexpanel_node_style_set_border)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_border.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_border.htm)

<a id="p-5cbe5142079a"></a>

## flexpanel_node_style_set_direction

Эта функция определяет свойства направления данного узла Flex. Она может быть одной из следующих членов энциклопедии:

[Сигнатура и параметры flexpanel_node_style_set_direction](../API/Flex_Panels.md#flexpanel_node_style_set_direction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_direction.htm)

<a id="p-51ae094fd19d"></a>

## flexpanel_node_style_set_display

Эта функция определяет свойства дисплея данного узла Flex. Она может быть одной из следующих частей:

[Сигнатура и параметры flexpanel_node_style_set_display](../API/Flex_Panels.md#flexpanel_node_style_set_display)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_display.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_display.htm)

<a id="p-99bcdd8e0b07"></a>

## flexpanel_node_style_set_flex

Эта функция определяет гибкое значение данного узла Flex Goard.

[Сигнатура и параметры flexpanel_node_style_set_flex](../API/Flex_Panels.md#flexpanel_node_style_set_flex)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex.htm)

<a id="p-27da8bf16649"></a>

## flexpanel_node_style_set_flex_basis

Эта функция определяет свойства флексбасиса данного узла Flex Goard.

[Сигнатура и параметры flexpanel_node_style_set_flex_basis](../API/Flex_Panels.md#flexpanel_node_style_set_flex_basis)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_basis.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_basis.htm)

<a id="p-d1613015ebcf"></a>

## flexpanel_node_style_set_flex_direction

Эта функция определяет свойства данного FlexStencils. Она может быть одной из следующих членов энциклопедии:

[Сигнатура и параметры flexpanel_node_style_set_flex_direction](../API/Flex_Panels.md#flexpanel_node_style_set_flex_direction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_direction.htm)

<a id="p-7ef121627b09"></a>

## flexpanel_node_style_set_flex_grow

Эта функция определяет свойства FlexGrow данного узла Flex Grow.

[Сигнатура и параметры flexpanel_node_style_set_flex_grow](../API/Flex_Panels.md#flexpanel_node_style_set_flex_grow)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_grow.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_grow.htm)

<a id="p-da1270748dfa"></a>

## flexpanel_node_style_set_flex_shrink

Эта функция определяет свойства флекссернков данного узла Flex Group.

[Сигнатура и параметры flexpanel_node_style_set_flex_shrink](../API/Flex_Panels.md#flexpanel_node_style_set_flex_shrink)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_shrink.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_shrink.htm)

<a id="p-3fc182b9af0b"></a>

## flexpanel_node_style_set_flex_wrap

Эта функция определяет свойства FlexWrap данного узла Flex Group. Она может быть одной из следующих членов энциклопедии:

[Сигнатура и параметры flexpanel_node_style_set_flex_wrap](../API/Flex_Panels.md#flexpanel_node_style_set_flex_wrap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_flex_wrap.htm)

<a id="p-9df4fa069148"></a>

## flexpanel_node_style_set_gap

Эта функция определяет размер проема данного узла Flex Place. Вы должны обеспечить канализацию, где применяется этот разрыв:

[Сигнатура и параметры flexpanel_node_style_set_gap](../API/Flex_Panels.md#flexpanel_node_style_set_gap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_gap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_gap.htm)

<a id="p-776263fc5bea"></a>

## flexpanel_node_style_set_height

Эта функция определяет значение высоты данного узла Flex.

[Сигнатура и параметры flexpanel_node_style_set_height](../API/Flex_Panels.md#flexpanel_node_style_set_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_height.htm)

<a id="p-1eec8998afc3"></a>

## flexpanel_node_style_set_justify_content

Эта функция определяет обосновываемое имущество данного узла Flex Group. Она может быть одним из следующих членов энциклопедии:

[Сигнатура и параметры flexpanel_node_style_set_justify_content](../API/Flex_Panels.md#flexpanel_node_style_set_justify_content)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_justify_content.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_justify_content.htm)

<a id="p-17c2471ea97e"></a>

## flexpanel_node_style_set_margin

Эта функция устанавливает предел для данного края (поясов) диска Flex.

[Сигнатура и параметры flexpanel_node_style_set_margin](../API/Flex_Panels.md#flexpanel_node_style_set_margin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_margin.htm)

<a id="p-1693ada3ec8f"></a>

## flexpanel_node_style_set_max_height

Эта функция устанавливает максимальное значение H8 для данного узла Flex Group.

[Сигнатура и параметры flexpanel_node_style_set_max_height](../API/Flex_Panels.md#flexpanel_node_style_set_max_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_height.htm)

<a id="p-c31161cae939"></a>

## flexpanel_node_style_set_max_width

Эта функция устанавливает максимальное значение Видта данного узла Flex Group.

[Сигнатура и параметры flexpanel_node_style_set_max_width](../API/Flex_Panels.md#flexpanel_node_style_set_max_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_max_width.htm)

<a id="p-4247d258bdca"></a>

## flexpanel_node_style_set_min_height

Эта функция определяет минимально-выраженное имущество данного узла Flex Group.

[Сигнатура и параметры flexpanel_node_style_set_min_height](../API/Flex_Panels.md#flexpanel_node_style_set_min_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_height.htm)

<a id="p-6548735700b2"></a>

## flexpanel_node_style_set_min_width

Эта функция определяет свойства минВидта данного узла Flex Goard.

[Сигнатура и параметры flexpanel_node_style_set_min_width](../API/Flex_Panels.md#flexpanel_node_style_set_min_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_min_width.htm)

<a id="p-5625dc21bf1f"></a>

## flexpanel_node_style_set_padding

Эта функция устанавливает накладки для данного края (поясов) Flex Place Node. Вы можете пройти один из следующих элементов энциклопедии для края:

[Сигнатура и параметры flexpanel_node_style_set_padding](../API/Flex_Panels.md#flexpanel_node_style_set_padding)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_padding.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_padding.htm)

<a id="p-22ee609e2a86"></a>

## flexpanel_node_style_set_position

Эта функция устанавливает встроенное положение данного Flex Poble узла. Вы должны указать край для установки положения, значение положения и единицу значения (будь то пиксели или процент).

[Сигнатура и параметры flexpanel_node_style_set_position](../API/Flex_Panels.md#flexpanel_node_style_set_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position.htm)

<a id="p-9910d61fabf6"></a>

## flexpanel_node_style_set_position_type

Эта функция определяет позиционное положение данного узла Flex Goard. Она может быть одним из следующих членов энциклопедии:

[Сигнатура и параметры flexpanel_node_style_set_position_type](../API/Flex_Panels.md#flexpanel_node_style_set_position_type)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_position_type.htm)

<a id="p-1f54f0657345"></a>

## flexpanel_node_style_set_width

Эта функция определяет ширину данного узла Flex.

[Сигнатура и параметры flexpanel_node_style_set_width](../API/Flex_Panels.md#flexpanel_node_style_set_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/flexpanel_node_style_set_width.htm)

<a id="p-57c650bb436d"></a>

## Styling Functions

На этой странице перечислены все функции стилизации, предусмотренные для Flex Groups.

Разделы страницы — Setters, Getters, Units.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| flexpanel_unit.point | — | Толкование значения как числа пикселей |
| flexpanel_unit.percent | — | Толкование стоимости в процентах |
| flexpanel_unit.auto | — | Использование автоматического калибрования для определения свойств, которые поддерживают его |
| unit | Flex Panel Unit Constant | Удельный показатель, один из членов энума в таблице выше |
| value | Real | Само значение |

Есть некоторые свойства, которые могут принимать либо абсолютное значение пикселя, либо процентное значение.

Получение функций для таких объектов, как flexpanel_node_style_get_width, возвратит struct с двумя членами:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/section_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/Styling_Functions/section_index.htm)

<a id="p-dfdb716a56df"></a>

## flexpanel_calculate_layout

Эта функция рассчитывает данные о компоновке данного узла и всех его детей. Рассчитанные модели возвращаются с помощью Flex Gall_node_layout_get_позиции.

[Сигнатура и параметры flexpanel_calculate_layout](../API/Flex_Panels.md#flexpanel_calculate_layout)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_calculate_layout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_calculate_layout.htm)

<a id="p-f7218e45a160"></a>

## flexpanel_create_node

Эта функция создает новый узел Flex Group.

[Сигнатура и параметры flexpanel_create_node](../API/Flex_Panels.md#flexpanel_create_node)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_create_node.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_create_node.htm)

<a id="p-e8e35a08a29b"></a>

## flexpanel_delete_node

Эта функция удаляет данный Flex% 1. Вы можете выбрать, следует ли также удалить все детские узлы, которые не будут делать по умолчанию.

[Сигнатура и параметры flexpanel_delete_node](../API/Flex_Panels.md#flexpanel_delete_node)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_delete_node.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_delete_node.htm)

<a id="p-09e16709dab7"></a>

## flexpanel_node_get_child

Эта функция предполагает поиск детского узла в данном родительском узле и возвращение ребенка.

[Сигнатура и параметры flexpanel_node_get_child](../API/Flex_Panels.md#flexpanel_node_get_child)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child.htm)

<a id="p-d5b5c76f8a63"></a>

## flexpanel_node_get_child_hash

Эта функция аналогична flexpanel_node_get_child, но для поиска ребенка требуется либо имя ребенка, либо хэш его имени.

[Сигнатура и параметры flexpanel_node_get_child_hash](../API/Flex_Panels.md#flexpanel_node_get_child_hash)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child_hash.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_child_hash.htm)

<a id="p-d814b27d736b"></a>

## flexpanel_node_get_data

Эта функция возвращает данные struct узла.

[Сигнатура и параметры flexpanel_node_get_data](../API/Flex_Panels.md#flexpanel_node_get_data)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_data.htm)

<a id="p-aed77c6e433a"></a>

## flexpanel_node_get_measure_function

Эта функция возвращает функцию измерения, установленную для данного узла Flex. Если не установлена, она возвратит undefined.

[Сигнатура и параметры flexpanel_node_get_measure_function](../API/Flex_Panels.md#flexpanel_node_get_measure_function)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_measure_function.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_measure_function.htm)

<a id="p-4e4ec18f3836"></a>

## flexpanel_node_get_name

Эта функция возвращает имя, установленное для данного узла. Вернет undefined, если имя не установлено.

[Сигнатура и параметры flexpanel_node_get_name](../API/Flex_Panels.md#flexpanel_node_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_name.htm)

<a id="p-e0fa25de87e4"></a>

## flexpanel_node_get_num_children

Эта функция возвращает количество детей в данном узле.

[Сигнатура и параметры flexpanel_node_get_num_children](../API/Flex_Panels.md#flexpanel_node_get_num_children)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_num_children.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_num_children.htm)

<a id="p-3fc935cfca92"></a>

## flexpanel_node_get_parent

Эта функция возвращает родительский узел данного узла или undefined, если у него нет родителя.

[Сигнатура и параметры flexpanel_node_get_parent](../API/Flex_Panels.md#flexpanel_node_get_parent)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_parent.htm)

<a id="p-4b4ab27ad2bc"></a>

## flexpanel_node_get_struct

Эта функция возвращает все свойства данного узла и его детей как struct.

[Сигнатура и параметры flexpanel_node_get_struct](../API/Flex_Panels.md#flexpanel_node_get_struct)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_get_struct.htm)

<a id="p-e9d9f6324fb0"></a>

## flexpanel_node_insert_child

Эта функция вставляет узел (второй аргумент) в корень узла (первый аргумент) в детстве.

[Сигнатура и параметры flexpanel_node_insert_child](../API/Flex_Panels.md#flexpanel_node_insert_child)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_insert_child.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_insert_child.htm)

<a id="p-9beac0090b43"></a>

## flexpanel_node_layout_get_position

Эта функция возвращает структ с информацией о компоновке данного узла. Вы должны были позвонить Flex Glack_classulate_layout, по крайней мере один раз на узле перед вызовом этого, иначе все возвращенные данные будут равны 0.

[Сигнатура и параметры flexpanel_node_layout_get_position](../API/Flex_Panels.md#flexpanel_node_layout_get_position)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| left | Real | Рассчитанное положение Х левого края узла |
| top | Real | Рассчитанное положение Y верхнего края узла |
| width | Real | Ширина узла |
| height | Real | Высота узла |
| bottom | Real | Положение нижнего края узла по отношению к нижнему краю базового контейнера |
| right | Real | Положение правого края узла по отношению к правому краю базового контейнера |
| hadOverflow | Boolean | Булевой сигнал, указывающий, переполнены ли детские узлы вне границ узла на главной оси, что может привести к обертке |
| direction | Flex Panel Layout Direction Constant | Направление планировки, используемое для этого узла |
| paddingLeft | Real | Значение посадки левого края |
| paddingRight | Real | Значение, при котором правый край загибается |
| paddingTop | Real | Значение на верхнем крае |
| paddingBottom | Real | Значение, при котором нижний край загибается |
| marginLeft | Real | Надбавка левого края |
| marginRight | Real | Надбавка правого края |
| marginTop | Real | Надбавка верхнего края |
| marginBottom | Real | Предельное значение нижнего края |
| node | Flex Panel Node | Узел, предназначенный для получения макета |
| relative | Boolean | Возвращение относительного положения (true, по умолчанию) или абсолютного положения (false) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_layout_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_layout_get_position.htm)

<a id="p-c134d13d4bde"></a>

## flexpanel_node_remove_all_children

Эта функция удаляет всех прямых детей из данного узла (но не удаляет их).

[Сигнатура и параметры flexpanel_node_remove_all_children](../API/Flex_Panels.md#flexpanel_node_remove_all_children)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_all_children.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_all_children.htm)

<a id="p-20fa4b14abec"></a>

## flexpanel_node_remove_child

Эта функция удаляет узел из списка родителей. Это не удалит узел из памяти, поэтому если он вам больше не нужен, вы также должны удалить его.

[Сигнатура и параметры flexpanel_node_remove_child](../API/Flex_Panels.md#flexpanel_node_remove_child)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_child.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_remove_child.htm)

<a id="p-a8620e153408"></a>

## flexpanel_node_set_measure_function

Эта функция устанавливает функцию измерения данного узла Flex Telective (должно быть листочковым узлом, т.е. узлом, не имеющим детей).

[Сигнатура и параметры flexpanel_node_set_measure_function](../API/Flex_Panels.md#flexpanel_node_set_measure_function)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_measure_function.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_measure_function.htm)

<a id="p-427c243a8d60"></a>

## flexpanel_node_set_name

Эта функция устанавливает название данного узла.

[Сигнатура и параметры flexpanel_node_set_name](../API/Flex_Panels.md#flexpanel_node_set_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/flexpanel_node_set_name.htm)

<a id="p-557faae5a92d"></a>

## Flex Panel Functions

На этой странице перечислены все функции, предусмотренные для Flex Groups.

Разделы страницы — General Functions, Basic Properties, Setters, Getters, Measure Function, Styling Functions.

Эти функции позволяют вам управлять узлами и отношениями между родителями и детьми.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/section_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Flex_Panels/Function_Reference/section_index.htm)
