# Setting Up And Version Information

[Все разделы](../Темы.md)

<a id="p-6d8f6d9dbe0d"></a>

## Reporting Errors

Хотя при создании системы GameMaker была проявлена большая осторожность, чтобы обеспечить ее стабильность и надежность, всегда существует возможность того, что вопрос может возникнуть с учетом характера программного обеспечения и многочисленных операционных систем, в которых оно работает.

**Команды и элементы**

- **Report A Bug Window** — "Справка -" — сообщите о варианте GameMaker Bug, который откроет окно, где вы сможете создать отчёт об ошибках внутри IDE.
- **Crash Detected Window** — В крайних случаях, когда GameMaker сработает полностью, вы можете увидеть на следующем стартапе, что репортер IDE говорит вам, что ранее была обнаружена авария, и он попросит вас отправить нам сообщение об ошибке.

Большинство ошибок IDE будет поймано на GameMaker, и вы можете увидеть ошибку, что GameMaker стал "нестабильным", что также побуждает вас сохранить ваши проекты, а затем закрыть и возобновить программу.

Если это случится, или вы заподозрите, что либо в Runtime, либо в IDE есть жучок, то мы попросим вас подать отчёт об ошибках с помощью опции A GameMaker Bug из Меню Справки.

Пожалуйста, также подумайте над тем, чтобы дать журналисту-жучке возможность послать нам копию вашего проекта, поскольку это может быть важно для воспроизведения вашей проблемы - мы не сможем помочь, если вы не предоставите проект.

ПРИМЕЧАНИЕ Все файлы, приложенные через Bug Reporter, загружаются в частном порядке и доступны только команде GameMaker (даже несмотря на то, что сам отчет об ошибках является открытым).

TIP Если вы забыли прикрепить ваш проект или любые дополнительные файлы к этому диалогу, вы можете использовать параметр &amp;quot; Загрузить &amp;quot; Баг/Тикет Выбор в меню Справка для загрузки этих файлов и получения ссылки, которую вы можете добавить к вашему выпуску.

ПРИМЕЧАНИЕ Если загрузка сообщения об ошибке не сработает, GameMaker может повторно загрузиться без включения проекта, если вы решили включить ваш проект. В этом случае вам следует использовать опцию, упомянутую в TIP выше, и включить ее в комментарий к отчёту об ошибке.

ПРИМЕЧАНИЕ: Вы можете получить возможность немедленно подписаться, если вы занесены в систему, но жучок не может быть представлен через ваш аккаунт GitHub и отправляется анонимно. У вас есть возможность продолжить анонимную отправку жучка или снова подписаться, чтобы попытаться записать его через ваш счет GitHub.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Error_Reporting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Error_Reporting.htm)

<a id="p-af7224802c7a"></a>

## Licencing &amp; Version Information

Есть различные версии лицензий, которые вы можете получить за GameMaker, выбор которых будет в значительной степени зависеть от аудитории, которую вы хотите нацелить, а также от того, хотите ли вы просто развлечься в играх или хотите их продать и распространить.

Обновленную информацию о GameMaker лицензии можно получить на следующих страницах:

Независимо от версии GameMaker, которую вы используете, они все потребуют одинаковую базовую схему перед использованием.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/GMS2_Version_Information.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/GMS2_Version_Information.htm)

<a id="p-ea502810a7af"></a>

## IDE Preferences

Окно преференций является важной частью GameMaker, так как это место, где вы можете установить и адаптировать свой опыт с использованием IDE, а также установить любую конкретную платформу SDK и т.д.

**Команды и элементы**

- **Import Preferences** — Кнопка "Импортных преференций" позволяет вам импортировать преференции с предыдущей установки GameMaker.
- **Back Up Preferences** — Если после изменения опций здесь для адаптации GameMaker к своим собственным вкусам, вы хотите подтвердить предпочтения, которые вы установили, вам нужно перейти к этой папке на Windows:
- **Preferences** — Вы можете открыть преференции GameMaker из меню Файл слева от IDE:

В этом разделе мы охватываем конкретные области окна преференций для МОД - применительно к отдельным целевым платформам см. раздел о преференциях Платформы.

Кнопка "Импортных преференций" позволяет вам импортировать преференции с предыдущей установки GameMaker.

Если после изменения опций здесь для адаптации GameMaker к своим собственным вкусам, вы хотите подтвердить предпочтения, которые вы установили, вам нужно перейти к этой папке на Windows:

ПРИМЕЧАНИЕ В предыдущих версиях GameMaker вместо папки Библиотеки/Применения была использована папка .config. GameMaker автоматически переносит содержимое старой папки в новую после ввода, если новая папка еще не существует.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences.htm)

<a id="p-f359d9afbccb"></a>

## Animation Curve Editor Preferences

Предпочтения кривых анимации используются для определения определенных свойств, когда вы работаете с редактором кривых анимации.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Anim_Curve_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Anim_Curve_Editor_Preferences.htm)

<a id="p-77c3ec167266"></a>

## Asset Browser Preferences

Преференции Asset Browser используются для определения определенных свойств для того, как функционирует Asset Browser и его элементы.

Разделы страницы — Confirm Dialogs.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Asset_Browser_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Asset_Browser_Preferences.htm)

<a id="p-13fd89f88715"></a>

## Extension Editor Preferences

Предпочтения редактора расширения охватывают несколько вариантов, связанных с сообщениями, которые вы показаны при его использовании, с точными подробностями, которые излагаются ниже:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Extension_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Extension_Editor_Preferences.htm)

<a id="p-f058cc211e9b"></a>

## Feather Preferences

Feather обеспечивает интеллектуальную доработку кода и усовершенствованную синтаксисную проверку в GML Code скриптах, наряду с вариантами интеллектуальной коррекции.

**Команды и элементы**

- **Base Options** — Основные параметры Feather включают следующие варианты:
- **Highlighting** — В этом разделе указаны параметры для изменения цветов, используемых для подчеркивания части вашего кода, чтобы отметить ошибку, предупреждение или предположение:
- **Message Severity** — Этот раздел содержит все правила Feather, используемые для проверки вашего кода, и позволяет вам корректировать строгость каждого правила.
- **Profile** — В этой коробке вы можете выбрать между предсказками для синтаксиса.
- **GM* Rules** — Вы можете установить правило как "Error", "Warn" или "Sugposement", которое влияет на то, как код нарушения правил сообщается вам в редакторе кода и в окне сообщений Feather.
- **Naming Rules** — Этот раздел позволяет вам установить правила названия активов, переменных и других частей GML Code.

На этой странице содержится информация по следующим частям Feather:

Основные параметры Feather включают следующие варианты:

В этом разделе указаны параметры для изменения цветов, используемых для подчеркивания части вашего кода, чтобы отметить ошибку, предупреждение или предположение:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Feather_Settings.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Feather_Settings.htm)

<a id="p-164b45a1aa37"></a>

## Font Editor Preferences

Для определения поведения редактора шрифта используются преференции. Ниже перечислены различные имеющиеся варианты, а также описание того, что каждый из них делает.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Font_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Font_Editor_Preferences.htm)

<a id="p-d4160bd74aa1"></a>

## GML Code Preferences

Преференции GML Code используются для определения того, каким образом некоторые языковые особенности кодирования будут отображаться в МОД GameMaker.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/GML_Code_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/GML_Code_Preferences.htm)

<a id="p-aba31678ae4c"></a>

## GML Visual Preferences

Преференции GML Visual используются для определения того, как выглядит и чувствует визуальный редактор.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/GML_Visual_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/GML_Visual_Preferences.htm)

<a id="p-0b0d49b5b1e8"></a>

## GMRT Preferences

Настоящий раздел содержит предпочтения для ГМРТ (GameMaker Runtime):

Раздел ГМРТ будет также содержать подразделы для каждой платформы, которая должна иметь различные параметры для ГМРТ по сравнению с параметрами рабочего времени ГСМ2 (которые будут определены в разделе &amp;quot; Plaform Prelisions &amp;quot; ).

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/GMRT_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/GMRT_Preferences.htm)

<a id="p-5067b6caa0a3"></a>

## Background Preferences

Предпочтения в отношении фона рабочего пространства и того, что он будет отображать, а также как его будут отображать.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Background.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Background.htm)

<a id="p-b09d9dca52f2"></a>

## Compiling Preferences

В рамках проекта &amp;quot; Компиляция преференций &amp;quot; рассматриваются некоторые варианты, связанные с выходом, при составлении игры для тестирования или создания пакета, а также некоторые области процесса составления.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Compiling.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Compiling.htm)

<a id="p-74bdf7b9d91b"></a>

## Confirm Dialogs Preferences

Предпочтения подтверждающего диалога касаются некоторых общих подтверждений, которые появятся при осуществлении определенных действий в рамках МОД GameMaker.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Confirm_Dialogs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Confirm_Dialogs.htm)

<a id="p-c3e3959c76c2"></a>

## Debugging Preferences

Предпочтения здесь связаны с отладчиком GameMaker и у вас есть следующие варианты:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Debugging.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Debugging.htm)

<a id="p-264d67c737a1"></a>

## Display Preferences

В преференциях для отображения вы можете установить параметры, связанные с отображением IDE:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Display.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Display.htm)

<a id="p-b2b863bee191"></a>

## File Watcher Preferences

Этот раздел предпочтений содержит опции для Файл Наблюдателя. В целом, эти настройки не должны редактироваться, но на некоторых системах - например, на тех, которые используют SSD в качестве резервного диска для файлов проекта - File Watcher может информировать вас об изменениях, когда вы делаете вещи, как просто сохранить проект или когда вы редактируете любой актив проекта, в этом случае вам может потребоваться изменить эти настройки.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/File_Watcher.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/File_Watcher.htm)

<a id="p-bf9e0f3ef10d"></a>

## GX.games Environments Preferences

Этот раздел позволяет изменить выбранную среду для GX.games. Вы можете выбрать между основной производственной средой и средой песчаного ящика.

Вы также можете установить путь, который содержит файлы JOSON в среде, где вы работаете.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/GXgames_Environments.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/GXgames_Environments.htm)

<a id="p-2fa0f3147dcb"></a>

## Go To Preferences

Здесь предпочтение для окна Go To, которое вы можете открыть с помощью клавиш / + T или с помощью правого щелчка на пустой участок в рабочем пространстве.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Go_To.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Go_To.htm)

<a id="p-9a7d7a037808"></a>

## Help Preferences

Руководство для помощи предназначено для работы как веб-страница, и даже если файлы могут храниться на месте (в зависимости от ваших параметров), оно требует использования внешнего браузера для просмотра. Здесь можно изменить следующие параметры, связанные с руководством для помощи:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Help.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Help.htm)

<a id="p-2a52b4bc0902"></a>

## Input Preferences

Предпочтения в отношении ввода контролируют некоторые аспекты мыши и клавиатуры в рамках ИДЕ.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Input.htm)

<a id="p-b805dcaa2e3a"></a>

## Output Windows Preferences

Предпочтения окна выхода контролируют различные цвета и форматирование различных окон вывода в ИДЕ. Каждое из различных окон имеет один и тот же набор вариантов, которые перечислены ниже:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Output_Windows.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Output_Windows.htm)

<a id="p-f548f08a60ce"></a>

## Paths Preferences

Предпочтения Пути контролируют различные файловые пути, требуемые элементами в GameMaker IDE, а также для любых внешних редакторов, которые вам нужны.

**Команды и элементы**

- **IDE** — В разделе ОИЭ предусмотрены следующие варианты:
- **External Editors** — Ниже приводятся варианты, которые можно было бы использовать в разделе &amp;quot; Внешние редакторы &amp;quot; :

В разделе ОИЭ предусмотрены следующие варианты:

Ниже приводятся варианты, которые можно было бы использовать в разделе &amp;quot; Внешние редакторы &amp;quot; :

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Paths.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Paths.htm)

<a id="p-d76b650343a2"></a>

## Power Saving Preferences

Предпочтения PowerSurvey здесь будут влиять на то, сколько энергии процессора и GPU будет использовано для создания GameMaker IDE (по существу это приведет к снижению базовой раматы, в которой работает программа, и к сокращению потребления энергии).

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Power_Saving.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Power_Saving.htm)

<a id="p-09bdc0fa87ce"></a>

## Prefab Library Preferences

Преференция библиотекы &amp;quot; Префаб &amp;quot; используется для определения того, как отображается библиотека &amp;quot; Префаб &amp;quot; (см.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Prefab_Library_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Prefab_Library_Preferences.htm)

<a id="p-1753ee0e3d6c"></a>

## Proxy Settings Preferences

Параметры преференции Poxi содержат параметры, связанные с опосредованным.

Некоторые из указанных выше полей являются факультативными, и если есть одна из них, которую вы не требуете, то вы можете просто оставить поле чистым.

Если ваш прокси требует имя пользователя и/или пароль, то вам нужно добавить их в поля, указанные в окне выше.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Proxy_Settings.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Proxy_Settings.htm)

<a id="p-b35dd72960b0"></a>

## Recent Windows Preferences

Предпочтения здесь содержат варианты того, как в списке последних Windows будут отображаться следующие элементы:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Recent_Windows.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Recent_Windows.htm)

<a id="p-629a13e6f36d"></a>

## Resources Preferences

Предпочтения в данном случае включают варианты того, как использовать определенные ресурсы в ваших проектах:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Resources.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Resources.htm)

<a id="p-8afa3760423e"></a>

## Workspace Preferences

Предпочтения здесь влияют на то, как вы передвигаетесь в различных рабочих местах GameMaker.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General/Workspace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General/Workspace.htm)

<a id="p-aa7484fea59c"></a>

## General Preferences

Общие преференции используются для определения общего поведения GameMaker IDE. Наиболее общие из них перечислены на основной странице, а многие другие делятся на несколько подкатегорий, о чем далее говорится на этой странице.

Вышеупомянутые варианты являются основными вариантами, имеющимися в рамках общих преференций, однако в нижеследующих подкатегорий у вас имеется ряд дополнительных вариантов:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/General_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/General_Preferences.htm)

<a id="p-21ecb777b883"></a>

## Image Editor Preferences

Для определения того, как выглядит и чувствует окно редактора изображения, используются преференции редактора.

Разделы страницы — Background, Confirm Dialogs, Grid Settings, Tools.

Преференции редактора изображений также имеют следующие подкатегории:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Image_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Image_Editor_Preferences.htm)

<a id="p-2f42bef7f9fb"></a>

## Inspector Preferences

Преференции Inspector используются для определения того, как выглядит и функционирует Inspector:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Inspector_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Inspector_Preferences.htm)

<a id="p-064d958bea57"></a>

## Language Preferences

Языковые преференции содержат варианты языка GameMaker:

В этом разделе содержатся следующие дополнительные меню преференций:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Language_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Language_Preferences.htm)

<a id="p-40a8df292459"></a>

## Certificate Preferences

Предпочтения в отношении сертификата используются для создания сертификата на рынке для загрузки или покупки активов. Бланк сертификата состоит из следующих разделов, если сертификат уже создан (более подробно см. ниже на этой странице, где подробно говорится о том, как создать сертификат):

Если вы ранее не сделали файл сертификата для использования Marketplace, вам следует нажать кнопку, обозначенную Create New Servication, на нижней части этого бланка.

Окно Marketplace New Service Window с такими данными вы можете нажать на кнопку Сертификат Create для создания файла *.pem.

ПРИМЕЧАНИЕ: Мы рекомендуем вам взять скриншот фактических параметров, а также сделать копию файла *.pem. Оба этих файла следует сохранить вместе в безопасное место для будущих ссылок, или в случае, если вам потребуется повторно установить GameMaker в какой-то момент.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Marketplace_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Marketplace_Preferences.htm)

<a id="p-604f0848c595"></a>

## Object Editor Preferences

Преференции Object Editor используются для определения определенных свойств окна Object Editor. Основной раздел содержит следующий вариант:

Разделы страницы — Confirm Dialogs.

Для Object Editor также существует следующая подкатегория:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Object_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Object_Editor_Preferences.htm)

<a id="p-aee20f7e1212"></a>

## Package Manager Preferences

В нем содержатся предпочтения для менеджера пакета:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Package_Manager_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Package_Manager_Preferences.htm)

<a id="p-c643ff7b9f19"></a>

## Particle Editor Preferences

Для определения того, как выглядит и функционирует редактор системы частиц, используются преференции редактора частиц.

Разделы страницы — Confirm Dialogs.

Для редактора системы частиц также имеется следующая подкатегория:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Particle_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Particle_Editor_Preferences.htm)

<a id="p-281ec14e69f0"></a>

## Plugin Preferences

Plugin Prelisions используется для контроля за любыми дополнительными модификациями, которые были добавлены в GameMaker IDE. По умолчанию этот раздел имеет один раздел, посвященный Source Control bigin для интеграции GameMaker проектов с Git.

Разделы страницы — Project Tool, Source Control (Git).

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Plugin_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Plugin_Preferences.htm)

<a id="p-796125b25f83"></a>

## Redefine Keys Preferences

Раздел Преференций Redefine Keys позволяет вам изменить карты различных клавиатур, представленных в GameMaker IDE.

Разделы страницы — Search, Command List, Clash Window, Filter Menu, Clearing Commands, Loading and Saving User Remaps.

Наверху вы можете найти панель поиска, которую вы можете использовать для поиска конкретных команд, введя имя (например, "Copy"), комбинацию ключей (например, "CTRL+C") или место (например, "Кодектор 2").

Нажатие на кнопку Поиск Кейс Поиск Сбоку рядом с поисковым полем позволяет вам искать, введя в него короткий путь.

Рядом со строкой поиска вы имеете меню Фильтр, которое описано в его собственном разделе позже на этой странице.

Связи с хот-догами, использующие SHIFT в качестве единственного изменяющего устройства, не могут быть определены, поскольку SHIFT используется для перекручивания напечатанных букв, которые невозможно отличить от выполняемого аккорда. Он может использоваться вместе с другими модующими устройствами для создания хот-договых связок, таких как CTRL + SHIFT + KEY.

УЧАТЬ, что любые существующие перекарты будут потеряны, если вы импортируете перекарты из файла.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Redefine_Keys_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Redefine_Keys_Preferences.htm)

<a id="p-f1273b71569d"></a>

## Room Editor Preferences

Для определения того, как будут выглядеть и вести себя Room Editor, используются преференции Room Editor.

Разделы страницы — Confirm Dialogs, Grid Settings, Smart Guides, UI Layers.

Для редактирования имеются и другие варианты из перечисленных ниже подкатегорий:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Room_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Room_Editor_Preferences.htm)

<a id="p-42ae82eb4c07"></a>

## Runtime Feeds Preferences

Преференции в отношении питания в режиме &amp;quot; Runtime &amp;quot; используются для отображения и изменения установленных в настоящее время периодов времени в режиме &amp;quot; Runtter &amp;quot; , а также времени работы в текущем режиме.

**Команды и элементы**

- **Remember last selection of modules** — Этот параметр изменяется, если и как показан диалог модуля &amp; Runtime.
- **Modify Current Runtime Modules** — Нажмите на эту кнопку, чтобы снова в любой момент ввести в диалог модуля &amp;quot; Запуск времени &amp;quot; .
- **Use Alternative DNS** — GameMaker позволяет вам использовать альтернативный сервер DNS, если вы хотите или если у вас возникают задержки с получением обновленных лент RSS.
- **Runtime RSS Feeds** — Этот раздел преференций в отношении питания в режиме &amp;quot; Runtime &amp;quot; связан с тем, где вы выводите инструменты в режиме работы и требуете ввести URL в ленту RSS.
- **Runtime Feeds** — После создания корма для работы в режиме &amp;quot; Runtime &amp;quot; в этом разделе будет включена подкатегория, и вы всегда должны иметь по крайней мере одну запись (по умолчанию это будет Master Feed).

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| OK | — | Этот параметр запоминает выбор модулей и не будет показывать диалог модуля &amp;quot; Runtime &amp;quot; каждый раз, когда вы устанавливаете время запуска. |
| Show Message | — | Этот параметр всегда показывает диалог при установке другого времени работы. |

GameMaker может иметь несколько различных версий рабочего времени, установленных одновременно, и вы можете установить, какой из них можно использовать из этого меню.

В идеале вы хотите использовать самые современные рабочие часы, но иногда у него может возникнуть проблема, или вас могут потребовать использовать более старые для совместимости и т.д., и поэтому вы можете изменить инструменты, которые используют GameMaker для создания вашей игры здесь.

Этот параметр изменяется, если и как показан диалог модуля &amp; Runtime.

ПРИМЕЧАНИЕ Текущая версия рабочего времени содержится в версии Детали, показываемой в правом верхнем углу IDE (см.

ПРИМЕЧАНИЕ, если вы покидаете текстовое поле пустым GameMaker, будет продолжать использовать настройки вашей системы DNS.

ВАШИ ВАШИ ВИД не могут отображать старые версии, которые не совместимы с этим ВИД. Если вы уже установили такие часы работы, двойное щелчок их не сделает ничего, как бы вы не могли нажать на них, чтобы удалить их.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Runtime_Feed_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Runtime_Feed_Preferences.htm)

<a id="p-67832a08e1a7"></a>

## Script Editor Preferences

Преференции редактора Скрипта определяют преференции, связанные с активами сценария.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Script_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Script_Editor_Preferences.htm)

<a id="p-24924d4d5727"></a>

## Sequences Preferences

Преференции последовательности используются для определения определенных свойств для того, как функционирует Sequence Editor и его элементы.

Разделы страницы — Confirm Dialogs, Smart Guides.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Sequences_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Sequences_Preferences.htm)

<a id="p-4b4e5fc96133"></a>

## Spline Editor Preferences

Преференции сплайн-редактора используются главным образом для определения того, как гладкие пути в редакторе "Перспективы", хотя они будут влиять на некоторые другие аспекты IDE (как и редактор физики).

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Spline_Editor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Spline_Editor.htm)

<a id="p-8ba1cba580e0"></a>

## Sprite Editor Preferences

Преференции Sprite Editor используются для определения того, как выглядит и функционирует Sprite Editor:

Разделы страницы — Confirm Dialogs, Nine Slice.

Для Sprite Editor также существуют следующие подкатегории:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Sprite_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Sprite_Editor_Preferences.htm)

<a id="p-96593d9e8338"></a>

## Start Page Preferences

Предположения, касающиеся стартовой страницы, позволяют изменить поведение стартовой страницы.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Start_Screen_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Start_Screen_Preferences.htm)

<a id="p-97b940bdd209"></a>

## {Code_Editor2_Name} Preferences

На этой странице описываются все предпочтения редактора кода 2 (Бета), который содержит следующие разделы:

**Команды и элементы**

- **Main** — В основном разделе содержатся следующие варианты:
- **Theme** — Тематический раздел позволяет вам изменить порядок передачи документов редактором.
- **Theme Selector** — В нем содержится меню сбрасывания для выбора темы, а по умолчанию "GameMaker Тёмная - по умолчанию".
- **General** — В этом разделе вы можете определить цвета, используемые в виде документа, такие как фон, предисловие, кэрет, линейный высвет и отбор.
- **Gutter** — В ней содержатся цвета элементов Гуттера, такие как фон и передние цвета, цвет разделителя между видом документа и сточной канавой, цвет подтачиваемого рельса и цвет заголовка документа.
- **Scopes** — Это позволяет вам редактировать цвет для каждой области, которая может быть обнаружена в документе.

Разделы страницы — Editor View, Scrollbars, Editor, Editing, Code Completion.

В основном разделе содержатся следующие варианты:

Тематический раздел позволяет вам изменить порядок передачи документов редактором.

Первый вариант — шрифт, используемый редактором кода 2.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Text_Editor_2_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Text_Editor_2_Preferences.htm)

<a id="p-fa5ac15e7c36"></a>

## {Code_Editor1_Name} Preferences

Для определения того, как выглядят и чувствуют редакторы различных кодов/писков, используются предпочтения редактора наследства.

**Команды и элементы**

- **Code Editor** — Цветовые предпочтения используются для изменения того, как редактор кода и сценария отображает различные тексты.
- **Visual Editor** — Предпочтения комментариев контролируют различные цвета и форматирование для любых комментариев, которые были добавлены к вашим GML Visual сценариям.

Помимо указанных выше вариантов, ниже описываются две подкатегории: редактор кодов и визуальный редактор.

Цветовые предпочтения используются для изменения того, как редактор кода и сценария отображает различные тексты.

При цветовых предпочтениях у вас разные варианты стилизации.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Text_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Text_Editor_Preferences.htm)

<a id="p-df97446b8664"></a>

## Tile Set Editor Preferences

Преференция редактора TileSet имеет следующий вариант для автонаймов:

Раздел подтверждающих каталогов имеет одно предпочтение:

Редактор Tile Set подтверждает диалоговые преференции. Это контролирует поведение по умолчанию при изменении круга или высоты в наборе.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Tile_Set_Editor_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Tile_Set_Editor_Preferences.htm)

<a id="p-4d6686bb8785"></a>

## Timeline Preferences

Преференции по срокам используются для определения определенных свойств, на которые вы работаете с редактором по времени.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/IDE_Preferences/Timeline_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/IDE_Preferences/Timeline_Preferences.htm)

<a id="p-b9719150af23"></a>

## Installation Guide

GameMaker предназначен для использования настольных компьютеров &amp;quot; макос &amp;quot; и &amp;quot; Windows &amp;quot; .

**Команды и элементы**

- **Stable, Beta and LTS** — Версия, которую вы скачаете со страницы загрузки, должна быть текущей Stable версии GameMaker.
- **Runtime Modules Dialog** — Каждый запуск в GameMaker году состоит из набора модулей.

На веб-сайте GameMaker вы можете загрузить и установить его.

После установки времени работы и любых обновления вы сможете использовать IDE и факультативно зарегистрироваться (требуется для создания исполнимых).

Следует отметить, что в зависимости от вида лицензии, который у вас имеется, вы можете потребовать установки дополнительных компонентов или принятия дополнительных мер для установки и использования GameMaker для конкретных платформ.

ПРИМЕЧАНИЕ Этот диалог всегда будет показан вам в первый раз, когда вы установите любую версию GameMaker начиная с 2022.11. Настройка по умолчанию - это запоминать ваш выбор и не показывать диалог снова в будущем, но вы можете установить последний выбор модуля в Puntime Feeds Prelisions для "Show Message" чтобы каждый раз снова показать диалог.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Installation_Guide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Installation_Guide.htm)

<a id="p-ad8f9ce530db"></a>

## Licencing &amp; Logging In

Вы можете начать и использовать GameMaker без составления аккаунта. Вас попросят создать счет, когда вы создадите исполнимый.

**Команды и элементы**

- **Licencing Information** — Информацию о различных лицензиях GameMaker и об их получении см. в ссылках на &amp; Вертикальную информацию.

Использовать меню Версия и Детали Счета для регистрации перед созданием исполнимых.

Информацию о различных лицензиях GameMaker и об их получении см. в ссылках на &amp; Вертикальную информацию.

После покупки любой новой лицензии за GameMaker, используйте опцию обновления в меню Версия и Детали Счета, чтобы ваши новые данные о лицензии были загружены.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Licencing_Information.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Licencing_Information.htm)

<a id="p-126f1706c729"></a>

## Platform Preferences

Этот раздел руководства охватывает различные параметры платформы, которые должны быть установлены до того, как вы сможете скомпилировать ваши игры для определенных целей. Обычно они должны быть созданы только один раз, чтобы начать с (хотя будущие обновления в графике работы могут потребовать от вас изменения определенных вещей, но они будут упомянуты в "Elease Notes") и используются для указания на любые SDK, которые требуются, и для установления базовых параметров компилирования того, как вы хотите GameMaker, чтобы вы составили свои игровые проекты для любой конкретной платформы.

Ниже приводится перечень всех имеющихся целевых платформ для стандартных лицензий:

Заметьте, что помимо установления этих предпочтений вам также нужно будет установить устройства, которые некоторые из этих платформ предназначены для целей, иначе вы не сможете составить или проверить свои проекты.

В руководстве не показаны различные предпочтения консолей (Xbox, PlayStation и Nintendo Switter) из-за различных юридических ограничений, существующих различными компаниями.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences.htm)

<a id="p-7f54ff070239"></a>

## Android

Предпочтения Андроида подразделяются на следующие различные разделы:

Упаковка с преференциями Android в верхнем ряду предпочтений вы можете установить максимальный размер памяти JDK Heap (по умолчанию 2GB).

Ниже у вас есть раздел для вариантов упаковки, который содержит только один чековый ящик:

Наконец-то мы пришли в Кейстор.

ПРИМЕЧАНИЕ Это не ваше имя или название компании, а имя файла, который будет создан. Если у вас уже есть клавиатурный файл из предыдущих проектов, то вы можете нажать на кнопку браузера файла здесь и направить GameMaker к ранее созданному файлу ключей (или нажать кнопку импорта).

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/Android.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/Android.htm)

<a id="p-fce3e14c6511"></a>

## GX.games

Предпочтения GX.games имеют следующие варианты:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/GX_Games_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/GX_Games_Preferences.htm)

<a id="p-d378d194f1dd"></a>

## HTML5

Преференции HTML5 имеют следующие варианты:

ВАЖНИЙ при использовании конкретного мишени (т.е. браузера) вместо этих предпочтений используются IP и портовые значения, установленные для данного устройства. Проверьте список ваших устройств с их деталями.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/HTML5.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/HTML5.htm)

<a id="p-d2cce6a01699"></a>

## Reddit

Предпочтения Reddit имеют следующие варианты:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/Reddit_Prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/Reddit_Prefs.htm)

<a id="p-c57b1e02ed7e"></a>

## Windows

Предпочтения Windows имеют следующие варианты:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/Windows.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/Windows.htm)

<a id="p-5edf4e29f315"></a>

## iOS

Предпочтения в отношении iOS имеют следующие варианты:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/iOS.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/iOS.htm)

<a id="p-6d67f6fb6f4b"></a>

## macOS

Предпочтения macOS имеют следующие варианты:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/macOS.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/macOS.htm)

<a id="p-d92b296d53a2"></a>

## tvOS

Предпочтения TvOS имеют следующие варианты:

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Platform_Preferences/tvOS.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Platform_Preferences/tvOS.htm)

<a id="p-16e1acb34ba4"></a>

## GameMaker Changelog

На этом веб-сайте перечислены все изменения для последних GameMaker версий.

**Команды и элементы**

- **Navigating GitHub** — На странице GitHub, связанной с этим, имеются две категории релизов: Open (содержащие незавершенные и будущие релизы) и Link (которые уже опубликованы для общественности).

Более глубокие изменения можно найти в GitHub.

Вышеупомянутые ссылки содержат изменения в отношении GameMaker 2023,8 и выше.

На странице GitHub, связанной с этим, имеются две категории релизов: Open (содержащие незавершенные и будущие релизы) и Link (которые уже опубликованы для общественности).

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Release_Notes.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Release_Notes.htm)

<a id="p-fc58230a432e"></a>

## Required SDKs

Сама GameMaker не имеет никаких особых требований, кроме тех, которые указаны на странице &amp;quot; Инструменты &amp;quot; , и будет устанавливать любые требуемые зависимости в первый раз, когда вы установите продукт в качестве части пакета. Однако если у вас есть какая-либо лицензия, помимо бесплатной лицензии, то вам также потребуется установить и поддерживать инструменты SDK и другие инструменты, необходимые для экспорта лицензии.

Полный список требуемых инструментов и SDK на платформе можно найти на странице требуемых SDK на странице GameMaker Wiki:

На боковом стержне выбрана страница требуемых SDKs для версии GameMaker, которую вы используете (например, 2024.14).

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Required_SDKs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Required_SDKs.htm)

<a id="p-2928a80afb90"></a>

## The Device Manager

Менеджер устройства может получить доступ, нажав кнопку карандаш в списке задач:

Разделы страницы — Android, HTML5, iOS, tvOS, macOS, Ubuntu (Linux).

Список задач, нажатие на эту кнопку откроет менеджер устройства, где вы сможете настроить различные устройства для целевых платформ, которые вы хотите скомпилировать и проверить (отметьте, что доступные платформы будут зависеть от лицензии, которую вы имеете, и не все из них могут быть видимы).

Все окна различных устройств имеют опцию внизу, чтобы очистить устройства, которая при щелчке удаляет все подключенные устройства из списка.

Как только вы установите свои устройства, вы сможете подключиться к любому из них из опций цели на вершине IDE GameMaker и тест/строительство вашей игры подтолкнет проект к этому устройству:

ПРИМЕЧАНИЕ: Если вы разрабатываете для iOS, то вы должны были сделать это сначала и установить рабочее соединение с Mac, которое вы хотите использовать для разработки.

ПРИМЕЧАНИЕ: Вы должны были ввести дистанционный логин в мишени. Это можно сделать, перейдя к преференциям -&gt; Обмен и использование дистанционного логина для пользователя, который вы хотите иметь доступ.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/The_Device_Manager.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/The_Device_Manager.htm)

<a id="p-c3256b307ef9"></a>

## Updating Guide

IDE GameMaker проверит обновленные данные при запуске и заставит вас загрузить последние имеющиеся обновления:

Вы также можете открыть это окно вручную с помощью Меню Справки.

Это дает вам возможность загрузить обновление, пропустить его для напоминания в следующий раз, когда IDE будет запущен и пропустить автоматический обновления в режиме времени до выхода нового.

Примечание Обновление не имеется на Убунту (Бета) GameMaker IDE.

[Руководство](https://manual.gamemaker.io/lts/en/Setting_Up_And_Version_Information/Updating_Guide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Setting_Up_And_Version_Information/Updating_Guide.htm)
