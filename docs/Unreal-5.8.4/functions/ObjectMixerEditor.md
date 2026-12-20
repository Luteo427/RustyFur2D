# ObjectMixerEditor

[Все модули](README.md)

## `` ObjectMixerBlueprintObjectFilter:GetColumnsToExclude ``

Указать список названий свойств, соответствующих столбцам, которые не должны отображаться.
Например, вы можете указать "Intensity" и "LightColor", чтобы они не включались и не отображались в интерфейсе.
Неуказанные столбцы могут быть включены пользователем в интерфейсе.

Результат — `` TSet<FName> ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetColumnsToExclude ``

## `` ObjectMixerBlueprintObjectFilter:GetColumnsToShowByDefault ``

Указать список имён свойств, соответствующий столбцам, которые вы хотите отображать по умолчанию.
Например, вы можете указать "Intensity" и "LightColor", чтобы отобразить только те столбцы свойств, которые по умолчанию установлены в пользовательском интерфейсе.
Неуказанные столбцы не будут отображаться по умолчанию, но могут быть включены пользователем в пользовательском интерфейсе.

Результат — `` TSet<FName> ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetColumnsToShowByDefault ``

## `` ObjectMixerBlueprintObjectFilter:GetForceAddedColumns ``

Указать список названий свойств в родительском классе, которые вы хотите отображать и которые не принадлежат указанному классу.
Указанные здесь свойства не переопределяют свойства, заданные в GetColumnsToExclude().
Например, ULightComponent отображает "LightColor" в панели сведений редактора,
но ULightComponent не имеет свойства с названием "LightColor". Это свойство находится в родительском классе, ULightComponentBase.
В этом случае значение ULightComponent задано, а значение PropertyInheritanceInclusionOptions — "Нет", поэтому "LightColor" по умолчанию не появляется.
Указать "LightColor" в этой функции, чтобы свойство "LightColor" отображалось в столбце, если
это свойство доступно для одного из указанных классов независимо от того, из какого родительского класса оно взято.

Результат — `` TSet<FName> ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetForceAddedColumns ``

## `` ObjectMixerBlueprintObjectFilter:GetObjectClassesToFilter ``

Вернуть базовые типы объектов, которые нужно отфильтровать для вашего уровня.
Например, если вы хотите работать с источниками света, следует вернуть ULightComponentBase.
Если вы хотите просмотреть свойства родительского или дочернего классов,
то нужно переопределить функции GetObjectMixerPropertyInheritanceInclusionOptions и GetForceAddedColumns.

Результат — `` TSet<UClass*> ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetObjectClassesToFilter ``

## `` ObjectMixerBlueprintObjectFilter:GetObjectClassesToPlace ``

Вернуть базовые классы акторов, которые должны быть доступны для размещения с помощью кнопки "Добавить".
Поддерживаются только подклассы AActor, которые имеют зарегистрированную фабрику.
Содержит большинство типов акторов движка.

Результат — `` TSet<TSubclassOf<AActor> > ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetObjectClassesToPlace ``

## `` ObjectMixerBlueprintObjectFilter:GetObjectMixerPlacementClassInclusionOptions ``

Указать, возвращать только указанные классы или классы родительских и дочерних элементов в режиме размещения.
По умолчанию устанавливается как \'None\', что учитывает только указанные классы.

Результат — `` EObjectMixerInheritanceInclusionOptions ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetObjectMixerPlacementClassInclusionOptions ``

## `` ObjectMixerBlueprintObjectFilter:GetObjectMixerPropertyInheritanceInclusionOptions ``

Указать, возвращать только свойства указанных классов или классов родительских и дочерних элементов.
По умолчанию устанавливается как "Нет", т. е. для учёта только свойств указанных классов.
Если вы не видите все необходимые свойства, попробуйте перегрузить эту функцию.

Результат — `` EObjectMixerInheritanceInclusionOptions ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetObjectMixerPropertyInheritanceInclusionOptions ``

## `` ObjectMixerBlueprintObjectFilter:GetPropertiesThatRequireListRefresh ``

Если изменится свойство, название которого найдено в этом наборе, панель будет обновлена.
Добавьте название свойства в этот список, если предполагается, что список как-либо изменится после изменения этого свойства.

Результат — `` TSet<FName> ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetPropertiesThatRequireListRefresh ``

## `` ObjectMixerBlueprintObjectFilter:GetShowTransientObjects ``

Определяет, следует ли отображать в списке переходные объекты (например, создаваемые объекты Sequencer). По умолчанию имеет значение false.

Результат — `` bool ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:GetShowTransientObjects ``

## `` ObjectMixerBlueprintObjectFilter:ShouldIncludeUnsupportedProperties ``

Если true, то можно выбирать не отображаемые в панели сведений и не поддерживаемые свойством SSingleProperty.
По умолчанию — "false".

Результат — `` bool ``.

Категория — Object Mixer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/ObjectMixerEditor.ObjectMixerBlueprintObjectFilter:ShouldIncludeUnsupportedProperties ``

