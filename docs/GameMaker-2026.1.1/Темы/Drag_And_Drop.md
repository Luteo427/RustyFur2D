# Drag And Drop

[Все разделы](../Темы.md)

<a id="p-75327a362c64"></a>

## {GML_Visual}

GML Visual — метод визуального скрипта для программирования с использованием GameMaker языка (GML), который состоит из блоков действий для построения логики игры визуальным и интуитивным образом, и является идеальным инструментом для людей, изучающих программирование, или для людей, у которых больше зрительные наклонности.

Раздел GML Visual руководства разделен на следующие разделы:

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Index.htm)

<a id="p-44257ffbf091"></a>

## Action Block Script Functions

Одним из наиболее важных активов в "The Asset Browser" является актив "Script". Скрипты являются особым активом в том смысле, что они по существу являются "контейнерами" для определенных пользователем функций и на самом деле не называются непосредственно в ваших играх.

Каждый скрипт GML Visual может иметь одну или несколько функций, определенных пользователем, и эти функции создаются с помощью действия Заявить новую функцию:

Заявить новую функцию Синтакс. Функции, которые вы здесь определяете, будут глобальными по сфере охвата и будут действовать так же, как любое встроенное действие GML Visual, т.е. они могут принимать различные значения - или вообще ни одного - так называемые аргументы (или параметры), а затем выполнять задачу, возвращая значение или ничего не возвращая, как это требуется.

Функция Звоните в Syntax для создания сценария GML Visual, вы просто используете правую кнопку мыши RMB в любом месте в Asset Browser и выбираете Create, затем Script.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Overview/Action_Block_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Overview/Action_Block_Functions.htm)

<a id="p-f6ccccca606c"></a>

## Applying Actions To Other Instances

Большинство мероприятий в GML Visual библиотеках имеют возможность применять их по-разному.

Разделы страницы — Self, Other, All, Object, Expression.

GML Visual Применяется к тому, что вы говорите GameMaker, это то, какой объект должен вести действие.

Ниже перечислены различные сферы охвата для осуществления действий, однако следует отметить, что изменение сферы охвата действий таким образом будет применяться только к этим действиям, а не к последующим действиям в рамках цепочки.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Overview/Applying_Actions_To_Other_Instances.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Overview/Applying_Actions_To_Other_Instances.htm)

<a id="p-1dbdc86794d4"></a>

## Changing {GML_Visual} To {GML_Code}

Еще одна особенность GML Visual заключается в том, что вы можете преобразовать его в GML Code, и таким образом увидеть, что именно происходит за сценой, когда вы используете действия. Прежде чем фактически изменить действия в код, вы можете сначала просмотреть их с помощью правильного меню мыши LivePreview:

Прямой просмотр, который откроет новое окно:

GML VisualLive Preview Окно Включает, изменяет или удаляет GML Visual действия, GML Live Preview будет обновлять, чтобы показать вам фактический код, который создается "за сценами".

Если вы решите, что хотите преобразовать GML Visual в код после просмотра, то это может быть сделано снова, нажав на правую кнопку мыши RMB в любом случае на рабочем пространстве с действиями и выбрав преобразование до GML Code.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Overview/Changing_DnD_To_Code.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Overview/Changing_DnD_To_Code.htm)

<a id="p-5ad9d39d0d76"></a>

## Constructing Action Block Code

Для того чтобы добавить поведение к объектам, вы можете создать свой код с помощью Action из различных библиотек, доступных для вас из Action Toolbox. Для начала вам потребуется создать новый проект GML Visual и затем создать новый объект (вы также можете присвоить объекту спрайте тоже, если потребуется).

Разделы страницы — Target Variables, Action Scope, Auto Complete, Action Expansion.

GML Visual Create Заметьте, что, когда вы добавляете новое событие, окно "код" открывается с вкладкой для данного события (см. изображение выше), и теперь вы можете перенести любое действие, которое вы хотите из Набора инструментов справа, в поле действия блока кода.

Когда вы перетащите действие из Набора инструментов в главное рабочее пространство блока действий, оно будет расширяться, чтобы показать вам имеющиеся аргументы (парометры), которые вы можете заполнить и изменить для установления поведения.

GML Visual Assign volution Вы можете видеть, что новое действие также показано слева от окна кода в краткой форме.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Overview/Constructing_Action_Block_Code.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Overview/Constructing_Action_Block_Code.htm)

<a id="p-d46bbc65b834"></a>

## {GML_Visual}​​​​​​​ Overview

GML Visual — это инструмент визуального скрипта, который может быть использован для создания ваших игр, не напечатав никакого кода. Это не значит, что вы не программируете код, когда используете GML Visual, как вы есть, только то, что ваш код создан и представлен визуальным образом с помощью «блоков» действий, а не текста.

Разделы страницы — Event Tabs, Action Overview, Action Block Workspace, Toolbox.

GML Visual Обзор Скриншот Выше изображен типичный объект, открытый на рабочем пространстве для редактирования.

GML Visual Скриншоты Свойства ниже вы можете найти больше информации по каждому из разделов:

Ниже приводится более подробная информация о том, как построить код блока действий, а также как определить масштаб действий, которые могут повлиять на различные вещи в рамках вашего проекта, и другие важные детали:

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Overview/DnD_Overview.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Overview/DnD_Overview.htm)

<a id="p-e497271a59de"></a>

## Right Mouse Button Menu Options

При работе с вашим кодом GML Visual вы можете нажать правую кнопку мыши на действие, на рабочее пространство или на текст в коротком списке слева, чтобы открыть меню Правой мыши:

В этом меню есть следующие параметры:

Следующие два варианта доступны только при открытии меню RMB на GML Visual узле:

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Overview/Right_Mouse_Button_Menu_Options.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Overview/Right_Mouse_Button_Menu_Options.htm)

<a id="p-c044632a13a6"></a>

## {GML_Visual}​​​​​​​ Reference

В этом разделе руководства перечислены все различные действия, доступные вам при использовании GML Visual для программирования вашей игры. Ниже вы можете найти каждую из различных библиотек, доступных вам из объекта GML Visual Набор инструментов, и в каждой библиотечной секции разъясняются отдельные действия вместе с примерами использования.

Помимо вышеупомянутых библиотек, у вас также есть библиотека Фаворитов, которая является специальным разделом Набора инструментов, где вы можете перетаскивать действия и поэтому держать все те, которые вы используете наиболее удобно, и есть также недавно использованная библиотека, которая будет содержать последние 5 действий, которые вы использовали:

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/DnD_Reference.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/DnD_Reference.htm)
