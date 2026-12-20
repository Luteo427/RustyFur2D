# AnimationBlueprintLibrary

[Все модули](README.md)

## `` AnimPoseExtensions:EvaluateAnimationBlueprintWithInputPose ``

Оценивает экземпляр схемы с анимацией с использованием указанной позы анимации и её значения входной позы, по результату генерируя допустимую позу анимации. Осторожно! Из-за использования этой функции возможно снижение производительности.

@param        InputPose                               Поза анимации, используемая для распространения значения узла входной позы внутри схемы с анимацией
@param        TargetSkeletalMesh              У объекта USkeletalMesh, используемого в качестве целевой скелетной сетки, должен быть такой же параметр USkeleton, как у InputPose и схемы с анимацией
@param        AnimationBlueprint              Схема с анимацией, с помощью которой генерируется AnimInstance. Служит для оценки выходной позы анимации.
@param        OutPose                                 Поза анимации для хранения данных, полученных по итогам оценки экземпляра схемы с анимацией

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputPose `` | `` FAnimPose `` | out, reference, const | — |
| `` TargetSkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` AnimationBlueprint `` | `` UAnimBlueprint* `` | — | — |
| `` OutPose `` | `` FAnimPose `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:EvaluateAnimationBlueprintWithInputPose ``

## `` AnimPoseExtensions:GetAnimPoseAtFrame ``

Оценивает базу последовательности анимации, чтобы сгенерировать допустимый экземпляр её позы

@param        AnimationSequenceBase   База последовательности анимации, относительно которой будет оцениваться поза
@param        FrameIndex                              Точно указанный кадр, в котором следует оценивать позу
@param        EvaluationOptions               Настройки, от которых зависит способ оценки позы
@param        Pose                                    Поза анимации для хранения оценённых данных

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` FrameIndex `` | `` int32 `` | — | — |
| `` EvaluationOptions `` | `` FAnimPoseEvaluationOptions `` | — | — |
| `` Pose `` | `` FAnimPose `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetAnimPoseAtFrame ``

## `` AnimPoseExtensions:GetAnimPoseAtTime ``

Оценивает базу последовательности анимации, чтобы сгенерировать допустимый экземпляр её позы

@param        AnimationSequenceBase   База последовательности анимации, относительно которой будет оцениваться поза
@param        Time                              Время, в которое следует оценивать позу
@param        EvaluationOptions               Настройки, от которых зависит способ оценки позы
@param        Pose                                    Поза анимации для хранения оценённых данных

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` Time `` | `` double `` | — | — |
| `` EvaluationOptions `` | `` FAnimPoseEvaluationOptions `` | — | — |
| `` Pose `` | `` FAnimPose `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetAnimPoseAtTime ``

## `` AnimPoseExtensions:GetBoneNames ``

Возвращает массив названий костей, содержащихся в позе

@param        Pose    Поза анимации, из которой будут извлечены названия
@param        Bones   Массив, по которому будут распространены названия костей

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` Bones `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetBoneNames ``

## `` AnimPoseExtensions:GetBonePose ``

Извлекает из позы преобразование для указанного имени кости

@param        Pose            Поза анимации, из которой будет извлечено преобразование
@param        BoneName        Имя кости, для которой извлекается преобразование
@param        Space           Пространство, в которое следует извлечь преобразование

@return       Возвращает преобразование кости в запрошенном пространстве, если оно найдено, иначе — преобразование идентификатора

Результат — `` FTransform ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` BoneName `` | `` FName `` | — | — |
| `` Space `` | `` EAnimPoseSpaces `` | — | `` Local `` |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetBonePose ``

## `` AnimPoseExtensions:GetCurveNames ``

Возвращает массив названий кривых, содержащихся в позе

@param        Pose    Поза анимации, из которой будут извлечены названия
@param        Curves   Массив, по которому будут распространены названия кривых

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` Curves `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetCurveNames ``

## `` AnimPoseExtensions:GetCurveWeight ``

Возвращает вес оценённой кривой, если он найден

@param   Pose            Поза анимации, из которой будет извлечено значение
@param   CurveName       Кривая, для которой будет извлечено весовое значение

@return Возвращает весовое значение кривой, если оно найдено, иначе — 0,f

Результат — `` float ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` CurveName `` | `` FName `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetCurveWeight ``

## `` AnimPoseExtensions:GetRefBonePose ``

Извлекает преобразование эталонной позы для кости с указанным именем

@param        Pose            Поза анимации, из которой извлекается преобразование
@param        BoneName        Имя кости, для которой извлекается преобразование
@param        Space           Пространство, в которое извлекается преобразование

@return       Возвращает преобразование кости в запрошенном пространстве, если оно найдено, иначе — вернуть преобразование идентификатора

Результат — `` FTransform ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` BoneName `` | `` FName `` | — | — |
| `` Space `` | `` EAnimPoseSpaces `` | — | `` Local `` |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetRefBonePose ``

## `` AnimPoseExtensions:GetRefPoseRelativeTransform ``

Извлекает относительное преобразование для эталонной позы между двумя костями с указанными именами

@param        Pose                    Поза анимации, из которой извлекается преобразование
@param        FromBoneName    Имя кости, являющейся исходной по отношению к извлекаемому преобразованию
@param        ToBoneName              Имя кости, являющейся целевой по отношению к извлекаемому преобразованию
@param        Space           Пространство, в которое следует извлечь преобразование

@return       Возвращает относительное преобразование в запрошенном пространстве для кости, если оно найдено, иначе — преобразование идентификатора

Результат — `` FTransform ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` FromBoneName `` | `` FName `` | — | — |
| `` ToBoneName `` | `` FName `` | — | — |
| `` Space `` | `` EAnimPoseSpaces `` | — | `` Local `` |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetRefPoseRelativeTransform ``

## `` AnimPoseExtensions:GetReferencePose ``

Распространяет по позе анимации эталонные позы, сохранённые для указанного USkeleton

@param        Skeleton                                Объект USkeleton, из которого будет извлекаться эталонная поза
@param        OutPose                                 Поза анимации, в которой будет содержаться эталонная поза

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` OutPose `` | `` FAnimPose `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetReferencePose ``

## `` AnimPoseExtensions:GetRelativeToRefPoseTransform ``

Извлекает относительное преобразование между эталонной позой и анимированной костью

@param        Pose                    Поза анимации, из которой извлекается преобразование
@param        BoneName                Имя кости, для которой извлекается относительное преобразование
param        Space                   Пространство, в которое следует извлечь преобразование

@return       Возвращает относительное преобразование в запрошенном пространстве для кости, если оно найдено, иначе — преобразование идентификатора

Результат — `` FTransform ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` BoneName `` | `` FName `` | — | — |
| `` Space `` | `` EAnimPoseSpaces `` | — | `` Local `` |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetRelativeToRefPoseTransform ``

## `` AnimPoseExtensions:GetRelativeTransform ``

Извлекает относительное преобразование между двумя костями с указанными именами

@param        Pose                    Поза анимации, из которой извлекается преобразование
@param        FromBoneName    Имя кости, являющейся исходной по отношению к извлекаемому преобразованию
@param        ToBoneName              Имя кости, являющейся целевой по отношению к извлекаемому преобразованию
@param        Space           Пространство, в которое следует извлечь преобразование

@return       Возвращает относительное преобразование в запрошенном пространстве для кости, если оно найдено, иначе — преобразование идентификатора

Результат — `` FTransform ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` FromBoneName `` | `` FName `` | — | — |
| `` ToBoneName `` | `` FName `` | — | — |
| `` Space `` | `` EAnimPoseSpaces `` | — | `` Local `` |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetRelativeTransform ``

## `` AnimPoseExtensions:GetSocketNames ``

Возвращает массив имён держателей, содержащихся в позе

@param        Pose    Поза анимации, из которой будут извлечены имена
@param        Sockets Массив, который будет заполнен именами держателей

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` Sockets `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetSocketNames ``

## `` AnimPoseExtensions:GetSocketPose ``

Извлекает из позы преобразование для указанного имени держателя

@param        Pose            Поза анимации, из которой будет извлечено преобразование
@param        SocketName      Имя держателя, для которого извлекается преобразование
@param        Space           Пространство, в которое следует извлечь преобразование

@return       Возвращает преобразование кости в запрошенном пространстве, если оно найдено, иначе — преобразование идентификатора

Результат — `` FTransform ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |
| `` SocketName `` | `` FName `` | — | — |
| `` Space `` | `` EAnimPoseSpaces `` | — | `` Local `` |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:GetSocketPose ``

## `` AnimPoseExtensions:IsValid ``

Возвращает наличие допустимых данных в позе анимации

@param        Pose    Поза анимации, проверяемая на допустимость

@return       Возвращает результат проверки

Результат — `` bool ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:IsValid ``

## `` AnimPoseExtensions:SetBonePose ``

Задаёт преобразование кости с указанным именем для получения позы

@param        Pose            Поза анимации, для которой задаётся преобразование
@param        Transform       Преобразование, задаваемое для кости
@param        BoneName        Имя кости
@param        Space           Пространство, в котором задаётся преобразование

Результат — `` void ``.

Категория — Animation|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pose `` | `` FAnimPose `` | out, reference | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` BoneName `` | `` FName `` | — | — |
| `` Space `` | `` EAnimPoseSpaces `` | — | `` Local `` |

`` /Script/AnimationBlueprintLibrary.AnimPoseExtensions:SetBonePose ``

## `` AnimationAttributeBlueprintLibrary:GetAttributeKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Animation|Attributes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationDataModel `` | `` TScriptInterface<IAnimationDataModel> `` | — | — |
| `` AttributeIdentifier `` | `` FAnimationAttributeIdentifier `` | out, reference, const | — |
| `` Time `` | `` float `` | — | — |
| `` Value `` | `` int32 `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationAttributeBlueprintLibrary:GetAttributeKey ``

## `` AnimationAttributeBlueprintLibrary:GetAttributeKeys ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Animation|Attributes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationDataModel `` | `` TScriptInterface<IAnimationDataModel> `` | — | — |
| `` AttributeIdentifier `` | `` FAnimationAttributeIdentifier `` | out, reference, const | — |
| `` OutTimes `` | `` TArray<float> `` | out | — |
| `` Values `` | `` TArray<int32> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationAttributeBlueprintLibrary:GetAttributeKeys ``

## `` AnimationAttributeBlueprintLibrary:SetAttributeKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Animation|Attributes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationDataController `` | `` TScriptInterface<IAnimationDataController> `` | — | — |
| `` AttributeIdentifier `` | `` FAnimationAttributeIdentifier `` | out, reference, const | — |
| `` Time `` | `` float `` | — | — |
| `` Value `` | `` int32 `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationAttributeBlueprintLibrary:SetAttributeKey ``

## `` AnimationAttributeBlueprintLibrary:SetAttributeKeys ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Animation|Attributes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationDataController `` | `` TScriptInterface<IAnimationDataController> `` | — | — |
| `` AttributeIdentifier `` | `` FAnimationAttributeIdentifier `` | out, reference, const | — |
| `` Times `` | `` TArray<float> `` | out, reference, const | — |
| `` Values `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationAttributeBlueprintLibrary:SetAttributeKeys ``

## `` AnimationBlueprintLibrary:AddAnimationNotifyEvent ``

Добавляет событие уведомления анимации к дорожке уведомлений в заданной анимации с заданными данными создания уведомления

Результат — `` UAnimNotify* ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |
| `` StartTime `` | `` float `` | — | — |
| `` NotifyClass `` | `` TSubclassOf<UAnimNotify> `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddAnimationNotifyEvent ``

## `` AnimationBlueprintLibrary:AddAnimationNotifyEventFromSource ``

Экспериментальная функция: добавляет пользовательское уведомление об анимации указанной последовательности анимации в заданное время и на указанной дорожке уведомлений.

Новое событие уведомления будет создано с помощью соответствующих данных, скопированных из предоставленного NotifyEvent. UAnimNotify извлекается из
NotifyEvent и, если оно не принадлежит последовательности анимации (не является частью её внешнего объекта), оно будет автоматически продублировано.
Копируются только свойства, доступные схемам Blueprint в NotifyEvent (например, TriggerWeightThreshold и NotifyTriggerChance).

@param AnimationSequenceBase  Последовательность анимации, в которую добавляется новое событие уведомления.
@param StartTime              Время (в секундах) в пределах последовательности, в которую должно быть помещено уведомление.
@param NotifyEvent            Событие уведомление источника, используемое для инициализации нового события. Его UAnimNotify будет извлечено и проверено.
@param NotifyTrackName        Название дорожки уведомления, на которую добавляется такое уведомление.
@return                       UAnimNotify, используемое в новом событии уведомления (исходном или продублированном).

Результат — `` UAnimNotify* ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` StartTime `` | `` float `` | — | — |
| `` NotifyEvent `` | `` FAnimNotifyEvent `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddAnimationNotifyEventFromSource ``

## `` AnimationBlueprintLibrary:AddAnimationNotifyEventObject ``

Добавляет конкретное уведомление анимации в последовательность анимации (необходимо, чтобы внешним объектом уведомления была последовательность анимации)

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` StartTime `` | `` float `` | — | — |
| `` Notify `` | `` UAnimNotify* `` | const | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddAnimationNotifyEventObject ``

## `` AnimationBlueprintLibrary:AddAnimationNotifyStateEvent ``

Добавляет событие состояния уведомления анимации к дорожке уведомлений в заданной анимации с заданными данными создания состояния уведомления

Результат — `` UAnimNotifyState* ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |
| `` StartTime `` | `` float `` | — | — |
| `` Duration `` | `` float `` | — | — |
| `` NotifyStateClass `` | `` TSubclassOf<UAnimNotifyState> `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddAnimationNotifyStateEvent ``

## `` AnimationBlueprintLibrary:AddAnimationNotifyStateEventObject ``

Добавляет конкретное состояние уведомления анимации в последовательность анимации (необходимо, чтобы внешним объектом состояния уведомления была последовательность анимации)

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` StartTime `` | `` float `` | — | — |
| `` Duration `` | `` float `` | — | — |
| `` NotifyState `` | `` UAnimNotifyState* `` | const | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddAnimationNotifyStateEventObject ``

## `` AnimationBlueprintLibrary:AddAnimationNotifyTrack ``

Добавляет в последовательность анимации дорожку уведомления анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|AnimationNotifies.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |
| `` TrackColor `` | `` FLinearColor `` | — | `` (R=1.000000,G=1.000000,B=1.000000,A=1.000000) `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddAnimationNotifyTrack ``

## `` AnimationBlueprintLibrary:AddAnimationSyncMarker ``

Добавляет маркер синхронизации анимации к дорожке уведомлений в заданной анимации с соответствующими названием и временем маркера

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MarkerSyncing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` MarkerName `` | `` FName `` | — | — |
| `` Time `` | `` float `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddAnimationSyncMarker ``

## `` AnimationBlueprintLibrary:AddCurve ``

Добавляет кривую анимации по типу и имени в указанную последовательность анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` CurveType `` | `` ERawCurveTrackTypes `` | — | `` RCT_Float `` |
| `` bMetaDataCurve `` | `` bool `` | — | `` false `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddCurve ``

## `` AnimationBlueprintLibrary:AddCurveMetaData ``

Добавляет запись метаданных кривой с указанным названием на скелете
@param       InCurveName                     Название искомой кривой
@param   bTransact           Если true, записать новую транзакцию
@return true, если запись была добавлена, false, если запись уже имелась

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` bTransact `` | `` bool `` | — | `` true `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddCurveMetaData ``

## `` AnimationBlueprintLibrary:AddFloatCurveKey ``

Добавляет ключ с плавающим значением к указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Time `` | `` float `` | const | — |
| `` Value `` | `` float `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddFloatCurveKey ``

## `` AnimationBlueprintLibrary:AddFloatCurveKeys ``

Добавляет несколько ключей с плавающим значением к указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Times `` | `` TArray<float> `` | out, reference, const | — |
| `` Values `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddFloatCurveKeys ``

## `` AnimationBlueprintLibrary:AddMetaData ``

Создаёт и добавляет экземпляр указанного класса MetaData в заданный ресурс анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | — | — |
| `` MetaDataClass `` | `` TSubclassOf<UAnimMetaData> `` | — | — |
| `` MetaDataInstance `` | `` UAnimMetaData* `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddMetaData ``

## `` AnimationBlueprintLibrary:AddMetaDataObject ``

Добавляет экземпляр указанного класса MetaData в заданный ресурс анимации (внешний объект MetaDataObject должен быть ресурсом анимации)

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | — | — |
| `` MetaDataObject `` | `` UAnimMetaData* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddMetaDataObject ``

## `` AnimationBlueprintLibrary:AddNodeAssetOverride ``

Добавляет для заданной AnimationBlueprint переопределение ресурсов анимации, заменяя все экземпляры цели переопределением

@param AnimBlueprint                                 Схема с анимацией, для которой добавляется или задаётся переопределение
@param Target                                                Ресурс анимации, для которого добавляется переопределение (переопределяются все экземпляры ресурса)
@param Override                                              Ресурс анимации, используемый для цели в качестве переопределяющего (нет соответствия типам)
@param bPrintAppliedOverrides                Устанавливает необходимость печати применённых переопределений

Результат — `` void ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimBlueprint `` | `` UAnimBlueprint* `` | — | — |
| `` Target `` | `` UAnimationAsset* `` | const | — |
| `` Override `` | `` UAnimationAsset* `` | — | — |
| `` bPrintAppliedOverrides `` | `` bool `` | — | `` false `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddNodeAssetOverride ``

## `` AnimationBlueprintLibrary:AddTransformationCurveKey ``

Добавляет ключ преобразования к указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Time `` | `` float `` | const | — |
| `` Transform `` | `` FTransform `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddTransformationCurveKey ``

## `` AnimationBlueprintLibrary:AddTransformationCurveKeys ``

Добавляет несколько ключей преобразования к указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Times `` | `` TArray<float> `` | out, reference, const | — |
| `` Transforms `` | `` TArray<FTransform> `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddTransformationCurveKeys ``

## `` AnimationBlueprintLibrary:AddVectorCurveKey ``

Добавляет ключ вектора к указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Time `` | `` float `` | const | — |
| `` Vector `` | `` FVector `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddVectorCurveKey ``

## `` AnimationBlueprintLibrary:AddVectorCurveKeys ``

Добавляет несколько ключей вектора к указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Times `` | `` TArray<float> `` | out, reference, const | — |
| `` Vectors `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddVectorCurveKeys ``

## `` AnimationBlueprintLibrary:AddVirtualBone ``

Добавляет в данную последовательность анимации виртуальную кость между исходной и целевой костями

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|VirtualBones.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` SourceBoneName `` | `` FName `` | — | — |
| `` TargetBoneName `` | `` FName `` | — | — |
| `` VirtualBoneName `` | `` FName `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:AddVirtualBone ``

## `` AnimationBlueprintLibrary:ContainsMetaDataOfClass ``

Проверяет наличие в заданном ресурсе анимации экземпляра метаданных указанного класса метаданных

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | const | — |
| `` MetaDataClass `` | `` TSubclassOf<UAnimMetaData> `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:ContainsMetaDataOfClass ``

## `` AnimationBlueprintLibrary:CopyAnimNotifiesFromSequence ``

Копирует уведомления анимации из исходной последовательности анимации в целевую. По необходимости создаёт дорожки для уведомления анимации. При успешном выполнении возвращает true.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` DestinationAnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` bDeleteExistingNotifies `` | `` bool `` | — | `` false `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:CopyAnimNotifiesFromSequence ``

## `` AnimationBlueprintLibrary:CopyAnimationCurveNamesToSkeleton ``

Обеспечивает добавление в NewSkeleton всех отсутствующих на нём названий кривых, в случае чего также обновляется SmartName на самой кривой

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldSkeleton `` | `` USkeleton* `` | — | — |
| `` NewSkeleton `` | `` USkeleton* `` | — | — |
| `` SequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveType `` | `` ERawCurveTrackTypes `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:CopyAnimationCurveNamesToSkeleton ``

## `` AnimationBlueprintLibrary:DoesBoneNameExist ``

Проверяет наличие кости с данным названием на скелете, ссылка на который имеется в данной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` BoneName `` | `` FName `` | — | — |
| `` bExists `` | `` bool `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:DoesBoneNameExist ``

## `` AnimationBlueprintLibrary:DoesCurveExist ``

Проверяет наличие кривой с данным названием на скелете, ссылка на который имеется в данной последовательности анимации

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` CurveType `` | `` ERawCurveTrackTypes `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:DoesCurveExist ``

## `` AnimationBlueprintLibrary:EvaluateBoneTimecodeAndSlateAttributesAtTime ``

Рассчитывает атрибуты временных кодов (например, "TCFrame", "TCSecond" и т. п.) и TCSlate корневой кости и возвращает итоговую подходящую длительность кадра.

@param AnimationSequenceBase: последовательность анимации, в которой необходимо рассчитать атрибуты корневой кости.
@param EvalTime: время (в секундах), на котором необходимо рассчитать атрибуты кости временного кода.
@param OutQualifiedFrameTime: подходящая длительность кадра по итогам оценки. Если у последовательности анимации задана частота кадров
    импортируемого файла, она же будет использоваться как частота кадров подходящей длительности кадра. В противном случае используется частота кадров выборки
 последовательности анимации. Если у кости нет атрибутов временных кодов или их невозможно рассчитать, пропускаемый объект не изменяется.
@param OutSlate:  Название Slate (если есть).  Если на корневой кости имеется TCSlate, возвращается пустая строка.

@return: true, если у корневой кости были атрибуты временных кодов, которые можно было рассчитать, и была задана подходящая длительность кадра, иначе — false.

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` EvalTime `` | `` float `` | const | — |
| `` OutQualifiedFrameTime `` | `` FQualifiedFrameTime `` | out | — |
| `` Slate `` | `` FString `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:EvaluateBoneTimecodeAndSlateAttributesAtTime ``

## `` AnimationBlueprintLibrary:EvaluateRootBoneTimecodeAttributesAtTime ``

Рассчитывает атрибуты временных кодов (например, TCFrame, TCSecond, и т. п.) корневой кости и возвращает итоговую скорректированную длительность кадра.

@param AnimationSequenceBase: последовательность анимации, в которой необходимо рассчитать атрибуты корневой кости.
@param EvalTime: время (в секундах), на котором необходимо рассчитать атрибуты кости временного кода.
@param OutQualifiedFrameTime: скорректированная длительность кадра по итогам расчёта. Если у последовательности анимации задана частота кадров
    импортируемого файла, она же будет использоваться как частота кадров скорректированной длительности кадра. В противном случае используется частота кадров выборки
 последовательности анимации. Если у кости нет атрибутов временных кодов или их невозможно рассчитать, пропускаемый объект не изменяется.
@return: true, если у корневой кости были атрибуты временных кодов, которые можно было рассчитать, и была задана скорректированная длительность кадра, иначе — false.

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` EvalTime `` | `` float `` | const | — |
| `` OutQualifiedFrameTime `` | `` FQualifiedFrameTime `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:EvaluateRootBoneTimecodeAttributesAtTime ``

## `` AnimationBlueprintLibrary:EvaluateRootBoneTimecodeSubframeAttributeAtTime ``

Рассчитывает атрибут временного кода подкадра (например, TCSubframe) корневой кости и возвращает итоговое значение.

Компонент подкадра FFrameTime ограничен диапазоном [0.0, 1.0), поэтому он не может точно представить вариант
использования, при котором метаданные временных кодов представляют значения подкадров в целочисленном виде, а не в виде процента от
кадра, как это делает движок. В таком случае компонент подкадра FQualifiedFrameTime, возвращаемый функцией
EvaluateRootBoneTimecodeAttributesAtTime(), может не отражать авторские метаданные подкадра.

Эта функция делает возможным доступ к значениям подкадра, которые были фактически созданы в авторских метаданных временного кода.

@param AnimationSequenceBase: последовательность анимации, в которой необходимо рассчитать атрибут подкадра корневой кости.
@param EvalTime: время (в секундах), на котором необходимо рассчитать атрибут кости временного кода подкадра.
@param OutSubframe: значение подкадра, полученное в итоге расчёта. Если у кости нет атрибута временного кода
 подкадра или его невозможно рассчитать, выходной параметр не изменяется.
@return: true, если у корневой кости был атрибут временного кода подкадра, который можно было рассчитать, и было задано значение, иначе — false.

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` EvalTime `` | `` float `` | const | — |
| `` OutSubframe `` | `` float `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:EvaluateRootBoneTimecodeSubframeAttributeAtTime ``

## `` AnimationBlueprintLibrary:ExtractRootTrackTransform ``

Получает корневое преобразование из необработанной анимации в нужный момент времени

Результат — `` FTransform ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` Time `` | `` float `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:ExtractRootTrackTransform ``

## `` AnimationBlueprintLibrary:FinalizeBoneAnimation ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:FinalizeBoneAnimation ``

## `` AnimationBlueprintLibrary:FindBonePathToRoot ``

Находит путь от указанной кости до корневой кости

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` BoneName `` | `` FName `` | — | — |
| `` BonePath `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:FindBonePathToRoot ``

## `` AnimationBlueprintLibrary:GetAdditiveAnimationType ``

Извлекает тип добавочной анимации для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Additive.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` AdditiveAnimationType `` | `` TEnumAsByte<EAdditiveAnimationType> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAdditiveAnimationType ``

## `` AnimationBlueprintLibrary:GetAdditiveBasePoseType ``

Извлекает тип добавочной базовой позы для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Additive.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` AdditiveBasePoseType `` | `` TEnumAsByte<EAdditiveBasePoseType> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAdditiveBasePoseType ``

## `` AnimationBlueprintLibrary:GetAnimNotifyEventDuration ``

Возвращает длительность NotifyEvent, только ненулевую для состояний уведомления анимации

Результат — `` float ``.

Категория — AnimationBlueprintLibrary|AnimationNotifies.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NotifyEvent `` | `` FAnimNotifyEvent `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimNotifyEventDuration ``

## `` AnimationBlueprintLibrary:GetAnimNotifyEventTriggerTime ``

Возвращает фактическое время срабатывания для NotifyEvent

Результат — `` float ``.

Категория — AnimationBlueprintLibrary|AnimationNotifies.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NotifyEvent `` | `` FAnimNotifyEvent `` | out, reference, const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimNotifyEventTriggerTime ``

## `` AnimationBlueprintLibrary:GetAnimationCurveNames ``

Извлекает имена отдельных кривых с плавающей запятой для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` CurveType `` | `` ERawCurveTrackTypes `` | — | — |
| `` CurveNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationCurveNames ``

## `` AnimationBlueprintLibrary:GetAnimationGraphs ``

Возвращает все графы анимации, содержащиеся в предоставленной схеме с анимацией

Результат — `` void ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationBlueprint `` | `` UAnimBlueprint* `` | — | — |
| `` AnimationGraphs `` | `` TArray<UAnimationGraph*> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationGraphs ``

## `` AnimationBlueprintLibrary:GetAnimationInterpolationType ``

Извлекает тип интерполяции анимации для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Interpolation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` InterpolationType `` | `` EAnimInterpolationType `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationInterpolationType ``

## `` AnimationBlueprintLibrary:GetAnimationNotifyEventNames ``

Извлекает все уникальные события уведомления анимации, найденные в данной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` EventNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationNotifyEventNames ``

## `` AnimationBlueprintLibrary:GetAnimationNotifyEvents ``

Извлекает все события уведомления анимации, найденные в данной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` NotifyEvents `` | `` TArray<FAnimNotifyEvent> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationNotifyEvents ``

## `` AnimationBlueprintLibrary:GetAnimationNotifyEventsForTrack ``

Извлекает все события уведомления анимации для указанного имени дорожки уведомлений из указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` NotifyTrackName `` | `` FName `` | — | — |
| `` Events `` | `` TArray<FAnimNotifyEvent> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationNotifyEventsForTrack ``

## `` AnimationBlueprintLibrary:GetAnimationNotifyTrackNames ``

Извлекает все уникальные названия дорожек уведомлений анимации, найденные в заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|AnimationNotifies.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` TrackNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationNotifyTrackNames ``

## `` AnimationBlueprintLibrary:GetAnimationSyncMarkers ``

Извлекает все маркеры синхронизации анимации для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MarkerSyncing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` Markers `` | `` TArray<FAnimSyncMarker> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationSyncMarkers ``

## `` AnimationBlueprintLibrary:GetAnimationSyncMarkersForTrack ``

Извлекает все маркеры синхронизации анимации для указанного имени дорожки уведомлений из указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MarkerSyncing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` NotifyTrackName `` | `` FName `` | — | — |
| `` Markers `` | `` TArray<FAnimSyncMarker> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationSyncMarkersForTrack ``

## `` AnimationBlueprintLibrary:GetAnimationTrackNames ``

Извлекает имена отдельных ATracks для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` TrackNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetAnimationTrackNames ``

## `` AnimationBlueprintLibrary:GetBoneCompressionSettings ``

Извлекает настройки сжатия костей для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Compression.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` CompressionSettings `` | `` UAnimBoneCompressionSettings* `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetBoneCompressionSettings ``

## `` AnimationBlueprintLibrary:GetBonePoseForFrame ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` BoneName `` | `` FName `` | — | — |
| `` Frame `` | `` int32 `` | — | — |
| `` bExtractRootMotion `` | `` bool `` | — | — |
| `` Pose `` | `` FTransform `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetBonePoseForFrame ``

## `` AnimationBlueprintLibrary:GetBonePoseForTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` BoneName `` | `` FName `` | — | — |
| `` Time `` | `` float `` | — | — |
| `` bExtractRootMotion `` | `` bool `` | — | — |
| `` Pose `` | `` FTransform `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetBonePoseForTime ``

## `` AnimationBlueprintLibrary:GetBonePosesForFrame ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` BoneNames `` | `` TArray<FName> `` | — | — |
| `` Frame `` | `` int32 `` | — | — |
| `` bExtractRootMotion `` | `` bool `` | — | — |
| `` Poses `` | `` TArray<FTransform> `` | out | — |
| `` PreviewMesh `` | `` USkeletalMesh* `` | const | `` None `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetBonePosesForFrame ``

## `` AnimationBlueprintLibrary:GetBonePosesForTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Pose.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` BoneNames `` | `` TArray<FName> `` | — | — |
| `` Time `` | `` float `` | — | — |
| `` bExtractRootMotion `` | `` bool `` | — | — |
| `` Poses `` | `` TArray<FTransform> `` | out | — |
| `` PreviewMesh `` | `` USkeletalMesh* `` | const | `` None `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetBonePosesForTime ``

## `` AnimationBlueprintLibrary:GetCurveCompressionSettings ``

Извлекает настройки сжатия кривых для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Compression.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` CompressionSettings `` | `` UAnimCurveCompressionSettings* `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetCurveCompressionSettings ``

## `` AnimationBlueprintLibrary:GetCurveMetaDataMaterial ``

Получает флаг материала для метаданных кривой
@param       CurveName       Название проверяемой кривой
@return true, если флаг установлен

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | const | — |
| `` CurveName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetCurveMetaDataMaterial ``

## `` AnimationBlueprintLibrary:GetCurveMetaDataMorphTarget ``

Получает флаг целевого объекта морфинга для метаданных кривой
@param       CurveName       Название проверяемой кривой
@return true, если флаг установлен

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | const | — |
| `` CurveName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetCurveMetaDataMorphTarget ``

## `` AnimationBlueprintLibrary:GetCurveMetaDataNames ``

Получить массив всех названий метаданных кривых
@param       OutNames        Получаемый массив названий метаданных

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | const | — |
| `` OutNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetCurveMetaDataNames ``

## `` AnimationBlueprintLibrary:GetFloatKeys ``

Извлекает несколько ключей с плавающим значением из указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Times `` | `` TArray<float> `` | out | — |
| `` Values `` | `` TArray<float> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetFloatKeys ``

## `` AnimationBlueprintLibrary:GetFloatValueAtTime ``

Извлекает оценённое значение с плавающей запятой для заданного времени из указанной анимационной кривой внутри заданной последовательности анимации

Результат — `` float ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Time `` | `` float `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetFloatValueAtTime ``

## `` AnimationBlueprintLibrary:GetFrameAtTime ``

Извлекает индекс кадра в указанный момент времени для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` Time `` | `` float `` | const | — |
| `` Frame `` | `` int32 `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetFrameAtTime ``

## `` AnimationBlueprintLibrary:GetMetaData ``

Извлекает все экземпляры метаданных из заданного ресурса анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | const | — |
| `` MetaData `` | `` TArray<UAnimMetaData*> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetMetaData ``

## `` AnimationBlueprintLibrary:GetMetaDataOfClass ``

Извлекает все экземпляры метаданных из заданного ресурса анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | const | — |
| `` MetaDataClass `` | `` TSubclassOf<UAnimMetaData> `` | — | — |
| `` MetaDataOfClass `` | `` TArray<UAnimMetaData*> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetMetaDataOfClass ``

## `` AnimationBlueprintLibrary:GetMontageSlotNames ``

Извлекает имена слотов анимации, которые применяются в заданном монтаже

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Montage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationMontage `` | `` UAnimMontage* `` | const | — |
| `` SlotNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetMontageSlotNames ``

## `` AnimationBlueprintLibrary:GetNodesOfClass ``

Возвращает все узлы графа анимации предоставленного класса узла, содержащиеся в предоставленной схеме с анимацией

Результат — `` void ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationBlueprint `` | `` UAnimBlueprint* `` | — | — |
| `` NodeClass `` | `` TSubclassOf<UAnimGraphNode_Base> `` | — | — |
| `` GraphNodes `` | `` TArray<UAnimGraphNode_Base*> `` | out | — |
| `` bIncludeChildClasses `` | `` bool `` | — | `` true `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetNodesOfClass ``

## `` AnimationBlueprintLibrary:GetNumCurveMetaData ``

@return число записей метаданных кривой на скелете *

Результат — `` int32 ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetNumCurveMetaData ``

## `` AnimationBlueprintLibrary:GetNumFrames ``

Извлекает количество кадров анимации для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` NumFrames `` | `` int32 `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetNumFrames ``

## `` AnimationBlueprintLibrary:GetNumKeys ``

Извлекает количество ключей анимации для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` NumKeys `` | `` int32 `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetNumKeys ``

## `` AnimationBlueprintLibrary:GetRateScale ``

Извлекает шкалу скорости (воспроизведения) для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` RateScale `` | `` float `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetRateScale ``

## `` AnimationBlueprintLibrary:GetRawTrackData ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RawTrackData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` TrackName `` | `` FName `` | const | — |
| `` PositionKeys `` | `` TArray<FVector> `` | out | — |
| `` RotationKeys `` | `` TArray<FQuat> `` | out | — |
| `` ScalingKeys `` | `` TArray<FVector> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetRawTrackData ``

## `` AnimationBlueprintLibrary:GetRawTrackPositionData ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RawTrackData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` TrackName `` | `` FName `` | const | — |
| `` PositionData `` | `` TArray<FVector> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetRawTrackPositionData ``

## `` AnimationBlueprintLibrary:GetRawTrackRotationData ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RawTrackData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` TrackName `` | `` FName `` | const | — |
| `` RotationData `` | `` TArray<FQuat> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetRawTrackRotationData ``

## `` AnimationBlueprintLibrary:GetRawTrackScaleData ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RawTrackData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` TrackName `` | `` FName `` | const | — |
| `` ScaleData `` | `` TArray<FVector> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetRawTrackScaleData ``

## `` AnimationBlueprintLibrary:GetRootMotionLockType ``

Извлекает тип блокировки корневого движения для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RootMotion.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` LockType `` | `` TEnumAsByte<ERootMotionRootLock::Type> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetRootMotionLockType ``

## `` AnimationBlueprintLibrary:GetSequenceLength ``

Извлекает длину заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` Length `` | `` float `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetSequenceLength ``

## `` AnimationBlueprintLibrary:GetSkeletonAdditionalPreviewMeshes ``

Возвращает дополнительные скелетные сетки предпросмотра для скелета

Результат — `` UDataAsset* ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetSkeletonAdditionalPreviewMeshes ``

## `` AnimationBlueprintLibrary:GetSkeletonPreviewMesh ``

Возвращает скелетную сетку предпросмотра для скелета, дополнительно находит её, если сетка предпросмотра не была установлена

Результат — `` USkeletalMesh* ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` bFindIfNotSet `` | `` bool `` | — | `` false `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetSkeletonPreviewMesh ``

## `` AnimationBlueprintLibrary:GetTimeAtFrame ``

Извлекает значение времени в указанном индексе кадра для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` Frame `` | `` int32 `` | const | — |
| `` Time `` | `` float `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetTimeAtFrame ``

## `` AnimationBlueprintLibrary:GetTransformationKeys ``

Извлекает несколько ключей преобразования из указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Times `` | `` TArray<float> `` | out | — |
| `` Values `` | `` TArray<FTransform> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetTransformationKeys ``

## `` AnimationBlueprintLibrary:GetUniqueMarkerNames ``

Извлекает все уникальные имена маркеров синхронизации анимации, содержащиеся в данной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MarkerSyncing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` MarkerNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetUniqueMarkerNames ``

## `` AnimationBlueprintLibrary:GetVariableFrameStrippingSettings ``

Извлекает настройки переменного сокращения кадров для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Compression.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` VariableFrameStrippingSettings `` | `` UVariableFrameStrippingSettings* `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetVariableFrameStrippingSettings ``

## `` AnimationBlueprintLibrary:GetVectorKeys ``

Извлекает несколько ключей вектора из указанной кривой анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` Times `` | `` TArray<float> `` | out | — |
| `` Values `` | `` TArray<FVector> `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:GetVectorKeys ``

## `` AnimationBlueprintLibrary:IsRootMotionEnabled ``

Проверяет включённость корневого движения для указанной последовательности анимации

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|RootMotion.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:IsRootMotionEnabled ``

## `` AnimationBlueprintLibrary:IsRootMotionLockForced ``

Проверяет включённость блокировки корневого движения для указанной последовательности анимации

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|RootMotion.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:IsRootMotionLockForced ``

## `` AnimationBlueprintLibrary:IsValidAnimNotifyTrackName ``

Проверяет, является или нет заданное название дорожки действительной дорожкой уведомлений анимации в последовательности анимации

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:IsValidAnimNotifyTrackName ``

## `` AnimationBlueprintLibrary:IsValidAnimationSyncMarkerName ``

Проверяет, является или нет заданное название маркера действительным названием маркера синхронизации анимации

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` MarkerName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:IsValidAnimationSyncMarkerName ``

## `` AnimationBlueprintLibrary:IsValidRawAnimationTrackName ``

Проверяет наличие заданного названия дорожки анимации в последовательности анимации

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` TrackName `` | `` FName `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:IsValidRawAnimationTrackName ``

## `` AnimationBlueprintLibrary:IsValidTime ``

Проверяет, находится или нет указанное значение времени в пределах длины заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | const | — |
| `` Time `` | `` float `` | const | — |
| `` IsValid `` | `` bool `` | out | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:IsValidTime ``

## `` AnimationBlueprintLibrary:RemoveAllAnimationNotifyTracks ``

Удаляет все дорожки уведомлений анимации из последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|AnimationNotifies.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAllAnimationNotifyTracks ``

## `` AnimationBlueprintLibrary:RemoveAllAnimationSyncMarkers ``

Удаляет все маркеры синхронизации анимации, найденные в последовательности анимации, и возвращает количество удалённых экземпляров

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MarkerSyncing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAllAnimationSyncMarkers ``

## `` AnimationBlueprintLibrary:RemoveAllBoneAnimation ``

Удаляет все данные дорожки анимации костей из заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAllBoneAnimation ``

## `` AnimationBlueprintLibrary:RemoveAllCurveData ``

Удаляет все данные кривых анимации из заданной последовательности анимации (необработанные кривые анимации [названия] невозможно удалить из скелета)

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAllCurveData ``

## `` AnimationBlueprintLibrary:RemoveAllMetaData ``

Удаляет все метаданные из указанного ресурса анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAllMetaData ``

## `` AnimationBlueprintLibrary:RemoveAllVirtualBones ``

Удаляет все виртуальные кости из указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|VirtualBones.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAllVirtualBones ``

## `` AnimationBlueprintLibrary:RemoveAnimationNotifyEventsByName ``

Удаляет события уведомления анимации, найденные в последовательности анимации по названию, и возвращает количество удалённых экземпляров названий

Результат — `` int32 ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` NotifyName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAnimationNotifyEventsByName ``

## `` AnimationBlueprintLibrary:RemoveAnimationNotifyEventsByTrack ``

Удаляет события уведомлений анимации, найденные в последовательности анимации по дорожке, и возвращает количество удалённых экземпляров названий

Результат — `` int32 ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAnimationNotifyEventsByTrack ``

## `` AnimationBlueprintLibrary:RemoveAnimationNotifyTrack ``

Удаляет дорожку уведомлений анимации из последовательности анимации по имени

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|AnimationNotifies.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAnimationNotifyTrack ``

## `` AnimationBlueprintLibrary:RemoveAnimationSyncMarkersByName ``

Удаляет все маркеры синхронизации анимации, найденные в последовательности анимации, названия которых совпадают с MarkerName, и возвращает количество удалённых экземпляров

Результат — `` int32 ``.

Категория — AnimationBlueprintLibrary|MarkerSyncing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` MarkerName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAnimationSyncMarkersByName ``

## `` AnimationBlueprintLibrary:RemoveAnimationSyncMarkersByTrack ``

Удаляет все маркеры синхронизации анимации, найденные в последовательности анимации, которые относятся к конкретной дорожке уведомлений, и возвращает количество удалённых экземпляров

Результат — `` int32 ``.

Категория — AnimationBlueprintLibrary|MarkerSyncing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` NotifyTrackName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveAnimationSyncMarkersByTrack ``

## `` AnimationBlueprintLibrary:RemoveBoneAnimation ``

Удаляет кривую анимации по названию из заданной последовательности анимации (необработанные кривые анимации [названия] невозможно удалить из скелета)

    @param AnimationSequence: AnimSequence
    @param BoneName: название удаляемой пользователем дорожки костей
    @param bIncludeChildren: true, если требуется удалить все дочерние элементы BoneName
@param bFinalize: если установить значение true, будет запускаться сжатие. Если задать для bFinalize значение false, то придётся запускать финализацию вручную.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Bones.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` BoneName `` | `` FName `` | — | — |
| `` bIncludeChildren `` | `` bool `` | — | `` true `` |
| `` bFinalize `` | `` bool `` | — | `` true `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveBoneAnimation ``

## `` AnimationBlueprintLibrary:RemoveBoneSelectiveAnimation ``

Удаляет кривую анимации по названию из заданной последовательности анимации (необработанные кривые анимации [названия] невозможно удалить из скелета)

    @param AnimationSequence: AnimSequence
    @param BoneName: название удаляемой пользователем дорожки костей
    @param bIncludeChildren : true, если пользователь хочет включить все дочерние элементы BoneName
    @param ChildrenExcluded: Если bIncludeChildren имеет значение true, это опциональный список дочерних костей, которые требуется исключить.
@param bExcludeRecursively : Если bChildrenExcluded не пуст, также будут исключены потомки костей в этом списке.
@param bFinalize : Если установлено true, будет запущено сжатие. Если задать для bFinalize значение false, то придётся запускать финализацию вручную.

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Bones.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` BoneName `` | `` FName `` | — | — |
| `` ChildrenExcluded `` | `` TArray<FName> `` | — | — |
| `` bIncludeChildren `` | `` bool `` | — | `` true `` |
| `` bExcludeRecursively `` | `` bool `` | — | `` false `` |
| `` bFinalize `` | `` bool `` | — | `` true `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveBoneSelectiveAnimation ``

## `` AnimationBlueprintLibrary:RemoveCurve ``

Удаляет кривую анимации по названию из заданной последовательности анимации (необработанные кривые анимации [названия] невозможно удалить из скелета)

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Curves.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` bRemoveNameFromSkeleton `` | `` bool `` | — | `` false `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveCurve ``

## `` AnimationBlueprintLibrary:RemoveCurveMetaData ``

Удаляет запись метаданных кривой по указанному названию.
@param CurveName     Название кривой, для которой необходимо удалить метаданные
@return true, если запись была успешно удалена (и, соответственно, существовала)

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveCurveMetaData ``

## `` AnimationBlueprintLibrary:RemoveMetaData ``

Удаляет указанный экземпляр метаданных из заданного ресурса анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | — | — |
| `` MetaDataObject `` | `` UAnimMetaData* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveMetaData ``

## `` AnimationBlueprintLibrary:RemoveMetaDataOfClass ``

Удаляет все экземпляры метаданных указанного класса из заданного ресурса анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|MetaData.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationAsset `` | `` UAnimationAsset* `` | — | — |
| `` MetaDataClass `` | `` TSubclassOf<UAnimMetaData> `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveMetaDataOfClass ``

## `` AnimationBlueprintLibrary:RemoveVirtualBone ``

Удаляет из данной последовательности анимации виртуальную кость с указанным названием

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|VirtualBones.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` VirtualBoneName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveVirtualBone ``

## `` AnimationBlueprintLibrary:RemoveVirtualBones ``

Удаляет из данной последовательности анимации виртуальные кости с указанными названиями

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|VirtualBones.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | const | — |
| `` VirtualBoneNames `` | `` TArray<FName> `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RemoveVirtualBones ``

## `` AnimationBlueprintLibrary:RenameCurveMetaData ``

Переименовывает запись метаданных кривой. Метаданные сохраняются, но при этом присваиваются другому названию кривой.
@param OldName       Название имеющейся записи кривой
@param NewName       Новое название записи
@return                      true, если название изменено успешно (т. е. старое название было найдено и новое название не конфликтовало с
                                     имеющейся записью)

Результат — `` bool ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` OldName `` | `` FName `` | — | — |
| `` NewName `` | `` FName `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:RenameCurveMetaData ``

## `` AnimationBlueprintLibrary:ReplaceAnimNotifies ``

Заменяет уведомления анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` OldNotifyClass `` | `` TSubclassOf<UAnimNotify> `` | — | — |
| `` NewNotifyClass `` | `` TSubclassOf<UAnimNotify> `` | — | — |
| `` OnNotifyReplaced `` | `` FOnNotifyReplaced `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:ReplaceAnimNotifies ``

## `` AnimationBlueprintLibrary:ReplaceAnimNotifyStates ``

Заменяет уведомления анимации в указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|NotifyEvents.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` OldNotifyClass `` | `` TSubclassOf<UAnimNotifyState> `` | — | — |
| `` NewNotifyClass `` | `` TSubclassOf<UAnimNotifyState> `` | — | — |
| `` OnNotifyStateReplaced `` | `` FOnNotifyStateReplaced `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:ReplaceAnimNotifyStates ``

## `` AnimationBlueprintLibrary:SetAdditiveAnimationType ``

Задаёт тип добавочной анимации для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Additive.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` AdditiveAnimationType `` | `` TEnumAsByte<EAdditiveAnimationType> `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetAdditiveAnimationType ``

## `` AnimationBlueprintLibrary:SetAdditiveBasePoseType ``

Задаёт тип добавочной базовой позы для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Additive.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` AdditiveBasePoseType `` | `` TEnumAsByte<EAdditiveBasePoseType> `` | const | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetAdditiveBasePoseType ``

## `` AnimationBlueprintLibrary:SetAnimationInterpolationType ``

Задаёт тип интерполяции анимации для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Interpolation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` InterpolationType `` | `` EAnimInterpolationType `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetAnimationInterpolationType ``

## `` AnimationBlueprintLibrary:SetBoneCompressionSettings ``

Задаёт настройки сжатия кости для данной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Compression.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` CompressionSettings `` | `` UAnimBoneCompressionSettings* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetBoneCompressionSettings ``

## `` AnimationBlueprintLibrary:SetCurveCompressionSettings ``

Задаёт настройки сжатия кривых значений для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Compression.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` CompressionSettings `` | `` UAnimCurveCompressionSettings* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetCurveCompressionSettings ``

## `` AnimationBlueprintLibrary:SetCurveMetaDataMaterial ``

Задать флаг материала для метаданных кривой
@param       CurveName                       Задаваемое название кривой
@param       bOverrideMaterial       Необходимость добавлять флаг материала

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` bOverrideMaterial `` | `` bool `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetCurveMetaDataMaterial ``

## `` AnimationBlueprintLibrary:SetCurveMetaDataMorphTarget ``

Задать флаг целевого объекта морфинга для метаданных кривой
@param       CurveName                               Задаваемое название кривой
@param       bOverrideMorphTarget    Необходимость добавлять флаг целевого объекта морфинга

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` CurveName `` | `` FName `` | — | — |
| `` bOverrideMorphTarget `` | `` bool `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetCurveMetaDataMorphTarget ``

## `` AnimationBlueprintLibrary:SetIsRootMotionLockForced ``

Включает или выключает блокировку корневого движения для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RootMotion.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` bForced `` | `` bool `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetIsRootMotionLockForced ``

## `` AnimationBlueprintLibrary:SetRateScale ``

Задаёт шкалу скорости (воспроизведения) для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequenceBase `` | `` UAnimSequenceBase* `` | — | — |
| `` RateScale `` | `` float `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetRateScale ``

## `` AnimationBlueprintLibrary:SetRootMotionEnabled ``

Задаёт включение корневого движения для данной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RootMotion.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` bEnabled `` | `` bool `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetRootMotionEnabled ``

## `` AnimationBlueprintLibrary:SetRootMotionLockType ``

Задаёт тип блокировки корневого движения для указанной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|RootMotion.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` RootMotionLockType `` | `` TEnumAsByte<ERootMotionRootLock::Type> `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetRootMotionLockType ``

## `` AnimationBlueprintLibrary:SetSkeletonAdditionalPreviewMeshes ``

Задаёт дополнительные скелетные сетки предпросмотра для скелета

Результат — `` void ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` AdditionalMeshes `` | `` UDataAsset* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetSkeletonAdditionalPreviewMeshes ``

## `` AnimationBlueprintLibrary:SetSkeletonPreviewMesh ``

Задаёт скелетную сетку предпросмотра для скелета, дополнительно помечает скелет как несохранённый

Результат — `` void ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` PreviewMesh `` | `` USkeletalMesh* `` | — | — |
| `` bMarkAsDirty `` | `` bool `` | — | `` true `` |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetSkeletonPreviewMesh ``

## `` AnimationBlueprintLibrary:SetVariableFrameStrippingSettings ``

Устанавливает настройки переменного сокращения кадров для заданной последовательности анимации

Результат — `` void ``.

Категория — AnimationBlueprintLibrary|Compression.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimationSequence `` | `` UAnimSequence* `` | — | — |
| `` VariableFrameStrippingSettings `` | `` UVariableFrameStrippingSettings* `` | — | — |

`` /Script/AnimationBlueprintLibrary.AnimationBlueprintLibrary:SetVariableFrameStrippingSettings ``

## `` OnNotifyReplaced__DelegateSignature ``

Delegate called when a notify was replaced

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldNotify `` | `` UAnimNotify* `` | const | — |
| `` NewNotify `` | `` UAnimNotify* `` | const | — |

`` /Script/AnimationBlueprintLibrary.OnNotifyReplaced__DelegateSignature ``

## `` OnNotifyStateReplaced__DelegateSignature ``

Delegate called when a notify state was replaced

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldNotifyState `` | `` UAnimNotifyState* `` | const | — |
| `` NewNotifyState `` | `` UAnimNotifyState* `` | const | — |

`` /Script/AnimationBlueprintLibrary.OnNotifyStateReplaced__DelegateSignature ``

