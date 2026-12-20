# MetasoundEditor

[Все модули](README.md)

## `` MetaSoundEditorBuilderListener:RemoveAllDelegates ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|MetaSound|BuilderListener.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MetasoundEditor.MetaSoundEditorBuilderListener:RemoveAllDelegates ``

## `` MetaSoundEditorSubsystem:AddBuilderDelegateListener ``

Добавьте для конструктора слушатель, используемый для добавления и удаления настраиваемых делегатов конструктора редактора.

Результат — `` UMetaSoundEditorBuilderListener* ``.

Категория — Audio|MetaSound|Builder|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBuilder `` | `` UMetaSoundBuilderBase* `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:AddBuilderDelegateListener ``

## `` MetaSoundEditorSubsystem:BuildToAsset ``

Создать заданный конструктор для ресурса MetaSound.
@param Author - Задаёт автор для документа заданного конструктора.
@param AssetName - Название создаваемого ресурса.
@param PackagePath - Путь пакета, по которому создаётся ресурс.
@param TemplateSoundWave - Настройки SoundWave, такие как затухание, модуляция и звуковой класс, будут скопированы из необязательного шаблона SoundWave.
Для конструкторов с готовыми настройками: шаблон SoundWave будет переопределять значения шаблона из ресурса, на который имеется ссылка.

Результат — `` TScriptInterface<IMetaSoundDocumentInterface> ``.

Категория — Audio|MetaSound|Builder|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBuilder `` | `` UMetaSoundBuilderBase* `` | — | — |
| `` Author `` | `` FString `` | — | — |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |
| `` TemplateSoundWave `` | `` USoundWave* `` | const | `` None `` |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:BuildToAsset ``

## `` MetaSoundEditorSubsystem:FindOrBeginBuilding ``

Возвращает конструктор для заданного ресурса MetaSound. Возвращает значение null при предоставлении временной системы MetaSound. Для поиска конструкторов для временных
систем MetaSound используйте API UMetaSoundBuilderSubsystem (FindPatchBuilder, FindSourceBuilder, FindBuilderByName и т. д.)

Результат — `` UMetaSoundBuilderBase* ``.

Категория — Audio|MetaSound|Builder|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MetaSound `` | `` TScriptInterface<IMetaSoundDocumentInterface> `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:FindOrBeginBuilding ``

## `` MetaSoundEditorSubsystem:FindOrCreateGraphInputMetadata ``

Найти метаданные ввода графа (включая информацию только для редактора по значениям с плавающей запятой) для заданного ввода. Если метаданные не существуют, создать их.

Результат — `` UMetaSoundFrontendMemberMetadata* ``.

Категория — Audio|MetaSound|Builder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBuilder `` | `` UMetaSoundBuilderBase* `` | — | — |
| `` InputName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:FindOrCreateGraphInputMetadata ``

## `` MetaSoundEditorSubsystem:GetBuildPage ``

Получить страницу сборки

Результат — `` FName ``.

Категория — Audio|MetaSound|Builder|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Builder `` | `` UMetaSoundBuilderBase* `` | — | — |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:GetBuildPage ``

## `` MetaSoundEditorSubsystem:SetBuildPage ``

Если данное название страницы реализовано в предоставленном конструкторе, задаёт страницу сборки.
Эта страница будет страницей, к которой будут применяться операции с графами (например, добавление узла)
по умолчанию, если название страницы не будет указано.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Builder `` | `` UMetaSoundBuilderBase* `` | — | — |
| `` PageName `` | `` FName `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:SetBuildPage ``

## `` MetaSoundEditorSubsystem:SetFocusedPage ``

Если заданное название страницы реализовано в предоставленном конструкторе, устанавливает целевую страницу (и сборку)
имеющегося конструктора как связанную страницу и назначает
странице прослушивания указанное название. Если для заданного конструктора открыт редактор ресурсов,
он при необходимости открывает или помещает в фокус пользователя связанный с этим редактором идентификатор страницы.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Builder `` | `` UMetaSoundBuilderBase* `` | — | — |
| `` PageName `` | `` FName `` | — | — |
| `` bOpenEditor `` | `` bool `` | — | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:SetFocusedPage ``

## `` MetaSoundEditorSubsystem:SetNodeLocation ``

Устанавливает визуальное местоположение на InLocation заданного узла InNode в документе заданного конструктора.

Результат — `` void ``.

Категория — Audio|MetaSound|Builder|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBuilder `` | `` UMetaSoundBuilderBase* `` | — | — |
| `` InNode `` | `` FMetaSoundNodeHandle `` | out, reference, const | — |
| `` InLocation `` | `` FVector2D `` | out, reference, const | — |
| `` OutResult `` | `` EMetaSoundBuilderResult `` | out | — |

`` /Script/MetasoundEditor.MetaSoundEditorSubsystem:SetNodeLocation ``

## `` MetaSoundPresetWidgetInterface:GetSupportedMetaSounds ``

Файлы MetaSound, готовые настройки которых поддерживаются этим виджетом. Если для параметра "Поддерживать все готовые настройки" установлено значение true, то этот виджет поддерживается всеми готовыми настройками, кроме тех, которые находятся в массиве "Исключения".
Файлы MetaSound в массивах "Включено"/"Исключения" могут быть как готовыми настройками MetaSound, так и не быть ими.
Если MetaSound не является готовой настройкой, то готовые настройки этого файла будут поддерживаться/исключаться этим виджетом.

Результат — `` void ``.

Категория — MetaSound Preset Widget.

Флаги — Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSupportAllPresets `` | `` bool `` | out | — |
| `` ExcludedMetaSounds `` | `` TArray<TScriptInterface<IMetaSoundDocumentInterface> > `` | out | — |
| `` IncludedMetaSounds `` | `` TArray<TScriptInterface<IMetaSoundDocumentInterface> > `` | out | — |

`` /Script/MetasoundEditor.MetaSoundPresetWidgetInterface:GetSupportedMetaSounds ``

## `` MetaSoundPresetWidgetInterface:OnAuditionStateChanged ``

Вызывается при начале и завершении прослушивания MetaSound. Предоставляет ссылку на звуковой компонент при запуске прослушивания, а также возвращает nullptr при остановке прослушивания.

Результат — `` void ``.

Категория — MetaSound Preset Widget.

Флаги — Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioComponent `` | `` UAudioComponent* `` | — | — |
| `` bIsAuditioning `` | `` bool `` | — | — |

`` /Script/MetasoundEditor.MetaSoundPresetWidgetInterface:OnAuditionStateChanged ``

## `` MetaSoundPresetWidgetInterface:OnConstructed ``

Вызывается при создании виджета заготовки, при этом предоставляется сборщик связанной заготовки MetaSound

Результат — `` void ``.

Категория — MetaSound Preset Widget.

Флаги — Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Builder `` | `` UMetaSoundBuilderBase* `` | — | — |

`` /Script/MetasoundEditor.MetaSoundPresetWidgetInterface:OnConstructed ``

## `` MetaSoundPresetWidgetInterface:OnInitializingTab ``

(Необязательный элемент) Вызывается при инициализации вкладки, владеющей указанным виджетом, для возможности реализации с целью предоставления отображаемых базовых настроек вкладки и информации.

Результат — `` void ``.

Категория — MetaSound Preset Widget.

Флаги — Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TabInfo `` | `` FMetaSoundTemplateWidgetTabInfo `` | out | — |

`` /Script/MetasoundEditor.MetaSoundPresetWidgetInterface:OnInitializingTab ``

## `` MetaSoundRandomizerViewModel:GetPitchMax ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — MetaSound|Randomizer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEditor.MetaSoundRandomizerViewModel:GetPitchMax ``

## `` MetaSoundRandomizerViewModel:GetPitchMin ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — MetaSound|Randomizer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetasoundEditor.MetaSoundRandomizerViewModel:GetPitchMin ``

## `` MetaSoundRandomizerViewModel:SetNumSounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MetaSound|Randomizer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumSounds `` | `` int32 `` | — | — |

`` /Script/MetasoundEditor.MetaSoundRandomizerViewModel:SetNumSounds ``

## `` MetaSoundRandomizerViewModel:SetPitchMax ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MetaSound|Randomizer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PitchMax `` | `` float `` | — | — |

`` /Script/MetasoundEditor.MetaSoundRandomizerViewModel:SetPitchMax ``

## `` MetaSoundRandomizerViewModel:SetPitchMin ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MetaSound|Randomizer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PitchMin `` | `` float `` | — | — |

`` /Script/MetasoundEditor.MetaSoundRandomizerViewModel:SetPitchMin ``

## `` MetaSoundTemplateWidgetInterface:IsSupportedTemplate ``

Сообщает о возможности поддержки этим виджетом указанного шаблона. Вызывается при инициализации
редактора MetaSound, чтобы определить, поддерживает ли реализованный шаблон указанный виджет.

Результат — `` void ``.

Категория — MetaSound|Template.

Флаги — Event, Public, HasOutParms, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ConfigName `` | `` FName `` | — | — |
| `` Builder `` | `` UMetaSoundBuilderBase* `` | const | — |
| `` bOutIsSupported `` | `` bool `` | out | — |

`` /Script/MetasoundEditor.MetaSoundTemplateWidgetInterface:IsSupportedTemplate ``

## `` MetaSoundTemplateWidgetInterface:OnAuditionStateChanged ``

Вызывается при начале и завершении прослушивания MetaSound. Предоставляет ссылку на звуковой компонент при запуске прослушивания, а также возвращает nullptr при остановке прослушивания.

Результат — `` void ``.

Категория — MetaSound|Template.

Флаги — Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioComponent `` | `` UAudioComponent* `` | — | — |
| `` bIsAuditioning `` | `` bool `` | — | — |

`` /Script/MetasoundEditor.MetaSoundTemplateWidgetInterface:OnAuditionStateChanged ``

## `` MetaSoundTemplateWidgetInterface:OnBuilderSet ``

Вызывается при инициализации конструктора (перед предварительной сборкой).

Результат — `` void ``.

Категория — MetaSound|Template.

Флаги — Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Builder `` | `` UMetaSoundBuilderBase* `` | — | — |

`` /Script/MetasoundEditor.MetaSoundTemplateWidgetInterface:OnBuilderSet ``

## `` MetaSoundTemplateWidgetInterface:OnInitializingTab ``

(Необязательный элемент) Вызывается при инициализации вкладки, владеющей указанным виджетом, для возможности реализации с целью предоставления отображаемых базовых настроек вкладки и информации.

Результат — `` void ``.

Категория — MetaSound|Template.

Флаги — Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TabInfo `` | `` FMetaSoundTemplateWidgetTabInfo `` | out | — |

`` /Script/MetasoundEditor.MetaSoundTemplateWidgetInterface:OnInitializingTab ``

## `` MetaSoundTemplateWidgetInterface:OnInitializingViewModel ``

(Необязательный элемент) Если предоставлен класс модели представления, автоматически инициализирует и устанавливает модель представления указанного класса для указанного виджета.

Результат — `` void ``.

Категория — MetaSound|Template.

Флаги — Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` TSubclassOf<UMetaSoundTemplateViewModelBase> `` | out | — |

`` /Script/MetasoundEditor.MetaSoundTemplateWidgetInterface:OnInitializingViewModel ``

## `` MetasoundEditorSettings:GetAuditionPageNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, RequiredAPI, Native, Static, Public.

`` /Script/MetasoundEditor.MetasoundEditorSettings:GetAuditionPageNames ``

## `` MetasoundEditorSettings:GetAuditionPlatformNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, RequiredAPI, Native, Static, Public.

`` /Script/MetasoundEditor.MetasoundEditorSettings:GetAuditionPlatformNames ``

## `` OnMetaSoundBuilderDocumentMetadataBoolChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewBool `` | `` bool `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderDocumentMetadataBoolChanged__DelegateSignature ``

## `` OnMetaSoundBuilderDocumentMetadataStringChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewString `` | `` FString `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderDocumentMetadataStringChanged__DelegateSignature ``

## `` OnMetaSoundBuilderDocumentMetadataTextArrayChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTextArray `` | `` TArray<FText> `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderDocumentMetadataTextArrayChanged__DelegateSignature ``

## `` OnMetaSoundBuilderDocumentMetadataTextChanged__DelegateSignature ``

BP Delegates for builder changes

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewText `` | `` FText `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderDocumentMetadataTextChanged__DelegateSignature ``

## `` OnMetaSoundBuilderGraphInputDefaultChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInputDefaultChangedArgs `` | `` FGraphInputDefaultChangedArgs `` | out, reference, const | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderGraphInputDefaultChanged__DelegateSignature ``

## `` OnMetaSoundBuilderGraphInterfaceMutate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexName `` | `` FName `` | — | — |
| `` DataType `` | `` FName `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderGraphInterfaceMutate__DelegateSignature ``

## `` OnMetaSoundBuilderGraphLiteralMutate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexName `` | `` FName `` | — | — |
| `` LiteralValue `` | `` FMetasoundFrontendLiteral `` | — | — |
| `` PageName `` | `` FName `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderGraphLiteralMutate__DelegateSignature ``

## `` OnMetaSoundBuilderGraphVertexBoolChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexName `` | `` FName `` | — | — |
| `` bNewBool `` | `` bool `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderGraphVertexBoolChanged__DelegateSignature ``

## `` OnMetaSoundBuilderGraphVertexIntChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexName `` | `` FName `` | — | — |
| `` NewInt `` | `` int32 `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderGraphVertexIntChanged__DelegateSignature ``

## `` OnMetaSoundBuilderGraphVertexRename__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldName `` | `` FName `` | — | — |
| `` NewName `` | `` FName `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderGraphVertexRename__DelegateSignature ``

## `` OnMetaSoundBuilderGraphVertexTextChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexName `` | `` FName `` | — | — |
| `` NewText `` | `` FText `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderGraphVertexTextChanged__DelegateSignature ``

## `` OnMetaSoundBuilderPageMutate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PageName `` | `` FName `` | — | — |

`` /Script/MetasoundEditor.OnMetaSoundBuilderPageMutate__DelegateSignature ``

