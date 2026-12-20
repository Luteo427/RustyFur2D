# Записи 548001–549000

[По модулям](README.md) · [Предыдущий том](symbols-0548.md) · [Следующий том](symbols-0550.md)

<a id="sym-548001"></a>

## UE::Online::FSessionsEOSGS::SetJoinInProgressAllowed

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 451 · function

```
void UE::Online::FSessionsEOSGS::SetJoinInProgressAllowed(EOS_HSessionModification & SessionModHandle,bool bIsJoinInProgressAllowed)
```

AST · строки 451–464

```
453 Объявляет — EOS_SessionModification_SetJoinInProgressAllowedOptions Options = {};
454 Записывает в Options.ApiVersion значение 1
455 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_SETJOININPROGRESSALLOWED_API_LATEST, 1)
457 Записывает в Options.bAllowJoinInProgress значение bIsJoinInProgressAllowed
459 Объявляет — EOS_EResult ResultCode = EOS_SessionModification_SetJoinInProgressAllowed(SessionModHandle, &Options);
460 Если (ResultCode != EOS_EResult::EOS_Success)
462   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_SessionModification_SetJoinInProgressAllowed failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548002"></a>

## UE::Online::FSessionsEOSGS::SetInvitesAllowed

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 466 · function

```
void UE::Online::FSessionsEOSGS::SetInvitesAllowed(EOS_HSessionModification & SessionModHandle,bool bAreInvitesAllowed)
```

AST · строки 466–479

```
468 Объявляет — EOS_SessionModification_SetInvitesAllowedOptions Options = {};
469 Записывает в Options.ApiVersion значение 1
470 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_SETINVITESALLOWED_API_LATEST, 1)
472 Записывает в Options.bInvitesAllowed значение bAreInvitesAllowed
474 Объявляет — EOS_EResult ResultCode = EOS_SessionModification_SetInvitesAllowed(SessionModHandle, &Options);
475 Если (ResultCode != EOS_EResult::EOS_Success)
477   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_SessionModification_SetInvitesAllowed failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548003"></a>

## UE::Online::FSessionsEOSGS::SetPermissionLevel

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 481 · function

```
void UE::Online::FSessionsEOSGS::SetPermissionLevel(EOS_HSessionModification & SessionModificationHandle,const ESessionJoinPolicy & NewJoinPolicy)
```

AST · строки 481–494

```
483 Объявляет — EOS_SessionModification_SetPermissionLevelOptions Options = { };
484 Записывает в Options.ApiVersion значение 1
485 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_SETPERMISSIONLEVEL_API_LATEST, 1)
487 Записывает в Options.PermissionLevel значение ToServiceType(NewJoinPolicy)
489 Объявляет — EOS_EResult ResultCode = EOS_SessionModification_SetPermissionLevel(SessionModificationHandle, &Options);
490 Если (ResultCode != EOS_EResult::EOS_Success)
492   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::SetPermissionLevel] EOS_SessionModification_SetPermissionLevel failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548004"></a>

## UE::Online::FSessionsEOSGS::SetBucketId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 496 · function

```
void UE::Online::FSessionsEOSGS::SetBucketId(EOS_HSessionModification & SessionModificationHandle,const FString & NewBucketId)
```

AST · строки 496–510

```
498 Объявляет — EOS_SessionModification_SetBucketIdOptions Options = { };
499 Записывает в Options.ApiVersion значение 1
500 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_SETBUCKETID_API_LATEST, 1)
502 Объявляет — const FTCHARToUTF8 BucketIdUtf8(*NewBucketId);
503 Записывает в Options.BucketId значение BucketIdUtf8.Get()
505 Объявляет — EOS_EResult ResultCode = EOS_SessionModification_SetBucketId(SessionModificationHandle, &Options);
506 Если (ResultCode != EOS_EResult::EOS_Success)
508   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::SetBucketId] EOS_SessionModification_SetBucketId failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548005"></a>

## UE::Online::FSessionsEOSGS::SetMaxPlayers

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 512 · function

```
void UE::Online::FSessionsEOSGS::SetMaxPlayers(EOS_HSessionModification & SessionModificationHandle,const uint32 & NewMaxPlayers)
```

AST · строки 512–525

```
514 Объявляет — EOS_SessionModification_SetMaxPlayersOptions Options = { };
515 Записывает в Options.ApiVersion значение 1
516 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_SETMAXPLAYERS_API_LATEST, 1)
518 Записывает в Options.MaxPlayers значение NewMaxPlayers
520 Объявляет — EOS_EResult ResultCode = EOS_SessionModification_SetMaxPlayers(SessionModificationHandle, &Options);
521 Если (ResultCode != EOS_EResult::EOS_Success)
523   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::SetMaxPlayers] EOS_SessionModification_SetMaxPlayers failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548006"></a>

## UE::Online::FSessionsEOSGS::AddAttribute

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 527 · function

```
void UE::Online::FSessionsEOSGS::AddAttribute(EOS_HSessionModification & SessionModificationHandle,const FSchemaAttributeId & Key,const FCustomSessionSetting & Value)
```

AST · строки 527–543

```
529 Объявляет — EOS_SessionModification_AddAttributeOptions Options = { };
530 Записывает в Options.ApiVersion значение 2
531 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_ADDATTRIBUTE_API_LATEST, 2)
533 Записывает в Options.AdvertisementType значение ToServiceType(Value.Visibility)
535 Объявляет — FSessionAttributeConverter<ESessionAttributeConversionType::ToService> SessionAttribute(Key, Value.Data);
536 Записывает в Options.SessionAttribute значение &SessionAttribute.GetAttributeData()
538 Объявляет — EOS_EResult ResultCode = EOS_SessionModification_AddAttribute(SessionModificationHandle, &Options);
539 Если (ResultCode != EOS_EResult::EOS_Success)
541   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::AddAttribute] EOS_SessionModification_AddAttribute failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548007"></a>

## UE::Online::FSessionsEOSGS::RemoveAttribute

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 545 · function

```
void UE::Online::FSessionsEOSGS::RemoveAttribute(EOS_HSessionModification & SessionModificationHandle,const FSchemaAttributeId & Key)
```

AST · строки 545–559

```
547 Объявляет — EOS_SessionModification_RemoveAttributeOptions Options = { };
548 Записывает в Options.ApiVersion значение 1
549 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_REMOVEATTRIBUTE_API_LATEST, 1)
551 Объявляет — const FTCHARToUTF8 KeyUtf8(Key.ToString());
552 Записывает в Options.Key значение KeyUtf8.Get()
554 Объявляет — EOS_EResult ResultCode = EOS_SessionModification_RemoveAttribute(SessionModificationHandle, &Options);
555 Если (ResultCode != EOS_EResult::EOS_Success)
557   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::RemoveAttribute] EOS_SessionModification_RemoveAttribute failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548008"></a>

## UE::Online::FSessionsEOSGS::WriteCreateSessionModificationHandle

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 561 · function

```
void UE::Online::FSessionsEOSGS::WriteCreateSessionModificationHandle(EOS_HSessionModification & SessionModificationHandle,const FCreateSession::Params & Params)
```

AST · строки 561–603

```
564 Если (const FCustomSessionSetting* HostAddressSetting = Params.SessionSettings.CustomSettings.Find(EOSGS_HOST_ADDRESS_ATTRIBUTE_KEY))
566   Объявляет — FString HostAddressStr = HostAddressSetting->Data.GetString();
567   Если (!HostAddressStr.IsEmpty())
569     Вызывает SetHostAddress(SessionModificationHandle, HostAddressStr)
574 Вызывает SetJoinInProgressAllowed(SessionModificationHandle, Params.SessionSettings.bAllowNewMembers)
577 Вызывает SetInvitesAllowed(SessionModificationHandle, Params.SessionSettings.bAllowNewMembers)
580 Вызывает AddAttribute(SessionModificationHandle, EOSGS_ALLOW_NEW_MEMBERS_ATTRIBUTE_KEY, { FSchemaVariant(Params.SessionSettings.bAllowNewMembers), ESchemaAttributeVisibility::Public })
581 Вызывает AddAttribute(SessionModificationHandle, EOSGS_ANTI_CHEAT_PROTECTED_ATTRIBUTE_KEY, { FSchemaVariant(Params.bAntiCheatProtected), ESchemaAttributeVisibility::Public })
582 Вызывает AddAttribute(SessionModificationHandle, EOSGS_IS_DEDICATED_SERVER_SESSION_ATTRIBUTE_KEY, { FSchemaVariant(IsRunningDedicatedServer()), ESchemaAttributeVisibility::Public })
584 Вызывает SetPermissionLevel(SessionModificationHandle, Params.SessionSettings.JoinPolicy)
586 Вызывает SetMaxPlayers(SessionModificationHandle, Params.SessionSettings.NumMaxConnections)
588 Вызывает AddAttribute(SessionModificationHandle, EOSGS_SCHEMA_NAME_ATTRIBUTE_KEY, { FSchemaVariant(Params.SessionSettings.SchemaName.ToString()), ESchemaAttributeVisibility::Public })
592 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& Entry : Params.SessionSettings.CustomSettings)
594   Вызывает AddAttribute(SessionModificationHandle, Entry.Key, Entry.Value)
598 Объявляет — const FCustomSessionSetting* NewBucketIdSetting = Params.SessionSettings.CustomSettings.Find(EOSGS_BUCKET_ID_ATTRIBUTE_KEY);
599 Если (NewBucketIdSetting)
601   Вызывает SetBucketId(SessionModificationHandle, NewBucketIdSetting->Data.GetString())
```

<a id="sym-548009"></a>

## UE::Online::FSessionsEOSGS::WriteUpdateSessionModificationHandle

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 605 · function

```
void UE::Online::FSessionsEOSGS::WriteUpdateSessionModificationHandle(EOS_HSessionModification & SessionModificationHandle,const FSessionSettingsUpdate & NewSettings)
```

AST · строки 605–659

```
608 Если (const FCustomSessionSetting* HostAddressSetting = NewSettings.UpdatedCustomSettings.Find(EOSGS_HOST_ADDRESS_ATTRIBUTE_KEY))
610   Объявляет — FString HostAddressStr = HostAddressSetting->Data.GetString();
611   Если (!HostAddressStr.IsEmpty())
613     Вызывает SetHostAddress(SessionModificationHandle, HostAddressStr)
617 Если (NewSettings.bAllowNewMembers.IsSet())
620   Вызывает SetJoinInProgressAllowed(SessionModificationHandle, NewSettings.bAllowNewMembers.GetValue())
623   Вызывает SetInvitesAllowed(SessionModificationHandle, NewSettings.bAllowNewMembers.GetValue())
626 Если (NewSettings.SchemaName.IsSet())
628   Вызывает AddAttribute(SessionModificationHandle, EOSGS_SCHEMA_NAME_ATTRIBUTE_KEY, { FSchemaVariant(NewSettings.SchemaName.GetValue().ToString()), ESchemaAttributeVisibility::Public })
631 Если (NewSettings.JoinPolicy.IsSet())
633   Вызывает SetPermissionLevel(SessionModificationHandle, NewSettings.JoinPolicy.GetValue())
636 Если (NewSettings.NumMaxConnections.IsSet())
638   Вызывает SetMaxPlayers(SessionModificationHandle, NewSettings.NumMaxConnections.GetValue())
642 Объявляет — const FCustomSessionSetting* NewBucketIdSetting = NewSettings.UpdatedCustomSettings.Find(EOSGS_BUCKET_ID_ATTRIBUTE_KEY);
643 Если (NewBucketIdSetting)
645   Вызывает SetBucketId(SessionModificationHandle, NewBucketIdSetting->Data.GetString())
650 Перебор — for (const FSchemaAttributeId& Key : NewSettings.RemovedCustomSettings)
652   Вызывает RemoveAttribute(SessionModificationHandle, Key)
655 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& Entry : NewSettings.UpdatedCustomSettings)
657   Вызывает AddAttribute(SessionModificationHandle, Entry.Key, Entry.Value)
```

<a id="sym-548010"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionSettingsImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 661 · function

```
TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsEOSGS::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

AST · строки 661–738

```
664 Объявляет — TOnlineResult<FGetSessionByName> Result = GetSessionByName({ Params.SessionName });
665 Если (Result.IsOk() && Result.GetOkValue().Session->GetSessionInfo().bIsLANSession)
667   Возвращает FSessionsLAN::UpdateSessionSettingsImpl(Params)
672 Объявляет — TPromise<TOnlineResult<FUpdateSessionSettings>> Promise;
673 Объявляет — TFuture<TOnlineResult<FUpdateSessionSettings>> Future = Promise.GetFuture();
675 Объявляет — EOS_Sessions_UpdateSessionModificationOptions UpdateSessionModificationOptions = {};
676 Записывает в UpdateSessionModificationOptions.ApiVersion значение 1
677 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_UPDATESESSIONMODIFICATION_API_LATEST, 1)
679 Объявляет — const FTCHARToUTF8 SessionNameUtf8(*Params.SessionName.ToString());
680 Записывает в UpdateSessionModificationOptions.SessionName значение SessionNameUtf8.Get()
682 Объявляет — EOS_HSessionModification SessionModificationHandle = nullptr;
683 Объявляет — EOS_EResult ResultCode = EOS_Sessions_UpdateSessionModification(SessionsHandle, &UpdateSessionModificationOptions, &SessionModificationHandle);
684 Если (ResultCode != EOS_EResult::EOS_Success)
686   Вызывает UE_LOGF(LogOnlineServices, Error, "[FSessionsEOSGS::UpdateSession] EOS_Sessions_UpdateSessionModification failed with result [%ls]", *LexToString(ResultCode))
688   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(ResultCode))
690   Возвращает Future
694 Вызывает WriteUpdateSessionModificationHandle(SessionModificationHandle, Params.Mutations)
697 Объявляет — FUpdateSessionImplEOSGS::Params UpdateSessionImplEOSGSParams = { MakeShared<FSessionModificationHandleEOSGS>(SessionModificationHandle), Params.Mutations.bAllowNewMembers.IsSet() ? FUpdateSessionJoinabilityParams{ Params.SessionName, Params.Mutations.bAllowNewMembers.GetValue() } : TOptional<FUpdateSessionJoinabilityParams>() // If bAllowNewMembers is not set, the TOptional will be unset too };
705 Вызывает UpdateSessionImplEOSGS(MoveTemp(UpdateSessionImplEOSGSParams)) .Next([this, Promise = MoveTemp(Promise), Params](TDefaultErrorResult<FUpdateSessionImplEOSGS>&& Result) mutable { if (Result.IsOk()) { TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ Params.SessionName }); if (GetMutableSessionByNameResult.IsOk()) { TSharedRef<FSessionCommon> FoundSession = GetMutableSessionByNameResult.GetOkValue().Session; // Now that the API Session update has processed successfully, we'll update our local session with the same data FSessionUpdate SessionUpdateData = BuildSessionUpdate(FoundSession, Params.Mutations); (*FoundSession) += SessionUpdateData; // We set the result and fire the event Promise.EmplaceValue(FUpdateSessionSettings::Result{ }); FSessionUpdated SessionUpdatedEvent{ Params.SessionName, SessionUpdateData }; SessionEvents.OnSessionUpdated.Broadcast(SessionUpdatedEvent); } else { Promise.EmplaceValue(GetMutableSessionByNameResult.GetErrorValue()); } } else { Promise.EmplaceValue(Result.GetErrorValue()); } })
737 Возвращает Future
```

<a id="sym-548011"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionSettingsImpl::__anona547d9ca0502

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 707 · function

```
UE::Online::FSessionsEOSGS::UpdateSessionSettingsImpl::__anona547d9ca0502(TDefaultErrorResult<FUpdateSessionImplEOSGS>&& Result)
```

Лямбда AST · строки 707–735

```
706 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
708 Если (Result.IsOk())
710   Объявляет — TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ Params.SessionName });
711   Если (GetMutableSessionByNameResult.IsOk())
713     Объявляет — TSharedRef<FSessionCommon> FoundSession = GetMutableSessionByNameResult.GetOkValue().Session;
716     Объявляет — FSessionUpdate SessionUpdateData = BuildSessionUpdate(FoundSession, Params.Mutations);
718     Обновляет (*FoundSession) операцией += с SessionUpdateData
721     Вызывает Promise.EmplaceValue(FUpdateSessionSettings::Result{ })
723     Объявляет — FSessionUpdated SessionUpdatedEvent{ Params.SessionName, SessionUpdateData };
724     Вызывает SessionEvents.OnSessionUpdated.Broadcast(SessionUpdatedEvent)
726   Иначе
728     Вызывает Promise.EmplaceValue(GetMutableSessionByNameResult.GetErrorValue())
731 Иначе
733   Вызывает Promise.EmplaceValue(Result.GetErrorValue())
```

<a id="sym-548012"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 740 · function

```
TFuture<TDefaultErrorResult<FUpdateSessionImplEOSGS>> UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS(FUpdateSessionImplEOSGS::Params && Params)
```

AST · строки 740–785

```
742 Объявляет — EOS_Sessions_UpdateSessionOptions UpdateSessionOptions = {};
743 Записывает в UpdateSessionOptions.ApiVersion значение 1
744 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_UPDATESESSION_API_LATEST, 1)
746 Записывает в UpdateSessionOptions.SessionModificationHandle значение Params.SessionModificationHandle->ModificationHandle
748 Объявляет — TPromise<TDefaultErrorResult<FUpdateSessionImplEOSGS>> Promise;
749 Объявляет — TFuture<TDefaultErrorResult<FUpdateSessionImplEOSGS>> Future = Promise.GetFuture();
751 Вызывает EOS_Async(EOS_Sessions_UpdateSession, SessionsHandle, UpdateSessionOptions, [this, Promise = MoveTemp(Promise), Params = MoveTemp(Params)](const EOS_Sessions_UpdateSessionCallbackInfo* Result) mutable { // If we only change bAllowNewMembers, the session update will yield an EOS_NoChange result, but we still need to continue to the next step if (Result->ResultCode != EOS_EResult::EOS_Success && Result->ResultCode != EOS_EResult::EOS_Sessions_OutOfSync && Result->ResultCode != EOS_EResult::EOS_NoChange) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_UpdateSession failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } // After the successful general update, if indicated, we'll update the joinability if (Params.UpdateJoinabilitySettings.IsSet()) { UpdateSessionJoinabilityImpl(MoveTemp(Params.UpdateJoinabilitySettings.GetValue())) .Next([this, NewSessionId = UTF8_TO_TCHAR(Result->SessionId), Promise = MoveTemp(Promise)](TDefaultErrorResult<FUpdateSessionJoinabilityImpl>&& Result) mutable { if (Result.IsOk()) { Promise.EmplaceValue(FUpdateSessionImplEOSGS::Result{ NewSessionId }); } else { Promise.EmplaceValue(Result.GetErrorValue()); } }); } else { Promise.EmplaceValue(FUpdateSessionImplEOSGS::Result{ FString(Result->SessionId) }); } })
784 Возвращает Future
```

<a id="sym-548013"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS::__anona547d9ca0602

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 753 · function

```
UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS::__anona547d9ca0602(const EOS_Sessions_UpdateSessionCallbackInfo* Result)
```

Лямбда AST · строки 753–782

```
752 Захват лямбды — [this, Promise = MoveTemp(Promise), Params = MoveTemp(Params)]
755 Если (Result->ResultCode != EOS_EResult::EOS_Success && Result->ResultCode != EOS_EResult::EOS_Sessions_OutOfSync && Result->ResultCode != EOS_EResult::EOS_NoChange)
757   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_UpdateSession failed with result [%ls]", *LexToString(Result->ResultCode))
758   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
759   Завершает вызов без значения
763 Если (Params.UpdateJoinabilitySettings.IsSet())
765   Вызывает UpdateSessionJoinabilityImpl(MoveTemp(Params.UpdateJoinabilitySettings.GetValue())) .Next([this, NewSessionId = UTF8_TO_TCHAR(Result->SessionId), Promise = MoveTemp(Promise)](TDefaultErrorResult<FUpdateSessionJoinabilityImpl>&& Result) mutable { if (Result.IsOk()) { Promise.EmplaceValue(FUpdateSessionImplEOSGS::Result{ NewSessionId }); } else { Promise.EmplaceValue(Result.GetErrorValue()); } })
778 Иначе
780   Вызывает Promise.EmplaceValue(FUpdateSessionImplEOSGS::Result{ FString(Result->SessionId) })
```

<a id="sym-548014"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS::__anona547d9ca0602::__anona547d9ca0702

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 767 · function

```
UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS::__anona547d9ca0602::__anona547d9ca0702(TDefaultErrorResult<FUpdateSessionJoinabilityImpl>&& Result)
```

Лямбда AST · строки 767–776

```
766 Захват лямбды — [this, NewSessionId = UTF8_TO_TCHAR(Result->SessionId), Promise = MoveTemp(Promise)]
768 Если (Result.IsOk())
770   Вызывает Promise.EmplaceValue(FUpdateSessionImplEOSGS::Result{ NewSessionId })
772 Иначе
774   Вызывает Promise.EmplaceValue(Result.GetErrorValue())
```

<a id="sym-548015"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 787 · function

```
TFuture<TDefaultErrorResult<FUpdateSessionJoinabilityImpl>> UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl(FUpdateSessionJoinabilityImpl::Params && Params)
```

AST · строки 787–880

```
789 Объявляет — TPromise<TDefaultErrorResult<FUpdateSessionJoinabilityImpl>> Promise;
790 Объявляет — TFuture<TDefaultErrorResult<FUpdateSessionJoinabilityImpl>> Future = Promise.GetFuture();
793 Объявляет — EOS_Sessions_CopyActiveSessionHandleOptions CopyActiveSessionHandleOptions = {};
794 Записывает в CopyActiveSessionHandleOptions.ApiVersion значение 1
795 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_COPYACTIVESESSIONHANDLE_API_LATEST, 1)
797 Объявляет — const FTCHARToUTF8 SessionNameUtf8(*Params.SessionName.ToString());
798 Записывает в CopyActiveSessionHandleOptions.SessionName значение SessionNameUtf8.Get()
800 Объявляет — EOS_HActiveSession ActiveSessionHandle;
801 Объявляет — EOS_EResult CopyActiveSessionHandleResult = EOS_Sessions_CopyActiveSessionHandle(SessionsHandle, &CopyActiveSessionHandleOptions, &ActiveSessionHandle);
802 Если (CopyActiveSessionHandleResult != EOS_EResult::EOS_Success)
804   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_CopyActiveSessionHandle failed with result [%ls]", *LexToString(CopyActiveSessionHandleResult))
808 Объявляет — EOS_ActiveSession_CopyInfoOptions CopyInfoOptions = {};
809 Записывает в CopyInfoOptions.ApiVersion значение 1
810 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ACTIVESESSION_COPYINFO_API_LATEST, 1)
812 Объявляет — EOS_ActiveSession_Info* ActiveSessionInfo = nullptr;
813 Объявляет — EOS_EResult CopyInfoResult = EOS_ActiveSession_CopyInfo(ActiveSessionHandle, &CopyInfoOptions, &ActiveSessionInfo);
814 Если (CopyInfoResult != EOS_EResult::EOS_Success)
816   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_ActiveSession_CopyInfo failed with result [%ls]", *LexToString(CopyInfoResult))
820 Если (Params.bAllowNewMembers)
823   Если (ActiveSessionInfo->State == EOS_EOnlineSessionState::EOS_OSS_InProgress)
825     Объявляет — EOS_Sessions_EndSessionOptions Options = {};
826     Записывает в Options.ApiVersion значение 1
827     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_ENDSESSION_API_LATEST, 1)
829     Записывает в Options.SessionName значение SessionNameUtf8.Get()
831     Вызывает EOS_Async(EOS_Sessions_EndSession, SessionsHandle, Options, [this, Promise = MoveTemp(Promise)](const EOS_Sessions_EndSessionCallbackInfo* Result) mutable { if (Result->ResultCode != EOS_EResult::EOS_Success && Result->ResultCode != EOS_EResult::EOS_Sessions_OutOfSync) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_EndSession failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } Promise.EmplaceValue(FUpdateSessionJoinabilityImpl::Result{ }); })
844   Иначе
846     Вызывает Promise.EmplaceValue(FUpdateSessionJoinabilityImpl::Result{ })
849 Иначе
852   Если (ActiveSessionInfo->State == EOS_EOnlineSessionState::EOS_OSS_Pending || ActiveSessionInfo->State == EOS_EOnlineSessionState::EOS_OSS_Ended)
854     Объявляет — EOS_Sessions_StartSessionOptions Options = {};
855     Записывает в Options.ApiVersion значение 1
856     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_STARTSESSION_API_LATEST, 1)
858     Записывает в Options.SessionName значение SessionNameUtf8.Get()
860     Вызывает EOS_Async(EOS_Sessions_StartSession, SessionsHandle, Options, [this, Promise = MoveTemp(Promise)](const EOS_Sessions_StartSessionCallbackInfo* Result) mutable { if (Result->ResultCode != EOS_EResult::EOS_Success && Result->ResultCode != EOS_EResult::EOS_Sessions_OutOfSync) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_StartSession failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } Promise.EmplaceValue(FUpdateSessionJoinabilityImpl::Result{ }); })
873   Иначе
875     Вызывает Promise.EmplaceValue(FUpdateSessionJoinabilityImpl::Result{ })
879 Возвращает Future
```

<a id="sym-548016"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl::__anona547d9ca0802

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 833 · function

```
UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl::__anona547d9ca0802(const EOS_Sessions_EndSessionCallbackInfo* Result)
```

Лямбда AST · строки 833–842

```
832 Захват лямбды — [this, Promise = MoveTemp(Promise)]
834 Если (Result->ResultCode != EOS_EResult::EOS_Success && Result->ResultCode != EOS_EResult::EOS_Sessions_OutOfSync)
836   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_EndSession failed with result [%ls]", *LexToString(Result->ResultCode))
837   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
838   Завершает вызов без значения
841 Вызывает Promise.EmplaceValue(FUpdateSessionJoinabilityImpl::Result{ })
```

<a id="sym-548017"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl::__anona547d9ca0902

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 862 · function

```
UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl::__anona547d9ca0902(const EOS_Sessions_StartSessionCallbackInfo* Result)
```

Лямбда AST · строки 862–871

```
861 Захват лямбды — [this, Promise = MoveTemp(Promise)]
863 Если (Result->ResultCode != EOS_EResult::EOS_Success && Result->ResultCode != EOS_EResult::EOS_Sessions_OutOfSync)
865   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_StartSession failed with result [%ls]", *LexToString(Result->ResultCode))
866   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
867   Завершает вызов без значения
870 Вызывает Promise.EmplaceValue(FUpdateSessionJoinabilityImpl::Result{ })
```

<a id="sym-548018"></a>

## UE::Online::FSessionsEOSGS::SendSingleSessionInviteImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 882 · function

```
TFuture<TDefaultErrorResult<FSendSingleSessionInviteImpl>> UE::Online::FSessionsEOSGS::SendSingleSessionInviteImpl(FSendSingleSessionInviteImpl::Params && Params)
```

AST · строки 882–913

```
884 Объявляет — TPromise<TDefaultErrorResult<FSendSingleSessionInviteImpl>> Promise;
885 Объявляет — TFuture<TDefaultErrorResult<FSendSingleSessionInviteImpl>> Future = Promise.GetFuture();
887 Объявляет — EOS_Sessions_SendInviteOptions SendInviteOptions = { };
888 Записывает в SendInviteOptions.ApiVersion значение 1
889 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_SENDINVITE_API_LATEST, 1)
891 Записывает в SendInviteOptions.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
893 Объявляет — const FTCHARToUTF8 SessionNameUtf8(*Params.SessionName.ToString());
894 Записывает в SendInviteOptions.SessionName значение SessionNameUtf8.Get()
896 Записывает в SendInviteOptions.TargetUserId значение GetProductUserIdChecked(Params.TargetAccountId)
898 Вызывает EOS_Async(EOS_Sessions_SendInvite, SessionsHandle, SendInviteOptions, [this, Promise = MoveTemp(Promise)](const EOS_Sessions_SendInviteCallbackInfo* Result) mutable { if (Result->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_SendInvite failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); } else { Promise.EmplaceValue(FSendSingleSessionInviteImpl::Result{ }); } })
912 Возвращает Future
```

<a id="sym-548019"></a>

## UE::Online::FSessionsEOSGS::SendSingleSessionInviteImpl::__anona547d9ca0a02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 900 · function

```
UE::Online::FSessionsEOSGS::SendSingleSessionInviteImpl::__anona547d9ca0a02(const EOS_Sessions_SendInviteCallbackInfo* Result)
```

Лямбда AST · строки 900–910

```
899 Захват лямбды — [this, Promise = MoveTemp(Promise)]
901 Если (Result->ResultCode != EOS_EResult::EOS_Success)
903   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_SendInvite failed with result [%ls]", *LexToString(Result->ResultCode))
904   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
906 Иначе
908   Вызывает Promise.EmplaceValue(FSendSingleSessionInviteImpl::Result{ })
```

<a id="sym-548020"></a>

## UE::Online::FSessionsEOSGS::LeaveSessionImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 915 · function

```
TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsEOSGS::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

AST · строки 915–969

```
918 Объявляет — TOnlineResult<FGetSessionByName> Result = GetSessionByName({ Params.SessionName });
919 Если (Result.IsOk() && Result.GetOkValue().Session->GetSessionInfo().bIsLANSession)
921   Возвращает FSessionsLAN::LeaveSessionImpl(Params)
926 Объявляет — TPromise<TOnlineResult<FLeaveSession>> Promise;
927 Объявляет — TFuture<TOnlineResult<FLeaveSession>> Future = Promise.GetFuture();
929 Объявляет — EOS_Sessions_DestroySessionOptions DestroySessionOptions = {};
930 Записывает в DestroySessionOptions.ApiVersion значение 1
931 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_DESTROYSESSION_API_LATEST, 1)
933 Объявляет — const FTCHARToUTF8 SessionNameUtf8(*Params.SessionName.ToString());
934 Записывает в DestroySessionOptions.SessionName значение SessionNameUtf8.Get()
936 Вызывает EOS_Async(EOS_Sessions_DestroySession, SessionsHandle, DestroySessionOptions, [this, Promise = MoveTemp(Promise), Params](const EOS_Sessions_DestroySessionCallbackInfo* Result) mutable { if (Result->ResultCode == EOS_EResult::EOS_Success || Result->ResultCode == EOS_EResult::EOS_NotFound) { TOnlineResult<FGetSessionByName> GetSessionByNameResult = GetSessionByName({ Params.SessionName }); if (GetSessionByNameResult.IsOk()) { TSharedRef<const ISession> FoundSession = GetSessionByNameResult.GetOkValue().Session; ClearSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId); } else if (GetSessionByNameResult.GetErrorValue() != Errors::NotFound()) { Promise.EmplaceValue(GetSessionByNameResult.GetErrorValue()); return; } Promise.EmplaceValue(FLeaveSession::Result{ }); FSessionLeft SessionLeftEvent; SessionLeftEvent.LocalAccountId = Params.LocalAccountId; SessionEvents.OnSessionLeft.Broadcast(SessionLeftEvent); } else { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_DestroySession failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } })
968 Возвращает Future
```

<a id="sym-548021"></a>

## UE::Online::FSessionsEOSGS::LeaveSessionImpl::__anona547d9ca0b02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 938 · function

```
UE::Online::FSessionsEOSGS::LeaveSessionImpl::__anona547d9ca0b02(const EOS_Sessions_DestroySessionCallbackInfo* Result)
```

Лямбда AST · строки 938–966

```
937 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
939 Если (Result->ResultCode == EOS_EResult::EOS_Success || Result->ResultCode == EOS_EResult::EOS_NotFound)
941   Объявляет — TOnlineResult<FGetSessionByName> GetSessionByNameResult = GetSessionByName({ Params.SessionName });
942   Если (GetSessionByNameResult.IsOk())
944     Объявляет — TSharedRef<const ISession> FoundSession = GetSessionByNameResult.GetOkValue().Session;
946     Вызывает ClearSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId)
948   Иначе
948     Если (GetSessionByNameResult.GetErrorValue() != Errors::NotFound())
950       Вызывает Promise.EmplaceValue(GetSessionByNameResult.GetErrorValue())
951       Завершает вызов без значения
954   Вызывает Promise.EmplaceValue(FLeaveSession::Result{ })
956   Объявляет — FSessionLeft SessionLeftEvent;
957   Записывает в SessionLeftEvent.LocalAccountId значение Params.LocalAccountId
958   Вызывает SessionEvents.OnSessionLeft.Broadcast(SessionLeftEvent)
960 Иначе
962   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_DestroySession failed with result [%ls]", *LexToString(Result->ResultCode))
963   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
964   Завершает вызов без значения
```

<a id="sym-548022"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchMaxResults

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 971 · function

```
void UE::Online::FSessionsEOSGS::SetSessionSearchMaxResults(FSessionSearchHandleEOSGS & SessionSearchHandle,uint32 MaxResults)
```

AST · строки 971–985

```
973 Объявляет — EOS_SessionSearch_SetMaxResultsOptions Options = { };
974 Записывает в Options.ApiVersion значение 1
975 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_SETMAXSEARCHRESULTS_API_LATEST, 1)
978 Записывает в Options.MaxSearchResults значение FMath::Clamp(MaxResults, 1, EOS_SESSIONS_MAX_SEARCH_RESULTS)
980 Объявляет — EOS_EResult ResultCode = EOS_SessionSearch_SetMaxResults(SessionSearchHandle.SearchHandle, &Options);
981 Если (ResultCode != EOS_EResult::EOS_Success)
983   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::SetSessionSearchMaxResults] EOS_SessionSearch_SetMaxResults failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548023"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchParameters

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 987 · function

```
void UE::Online::FSessionsEOSGS::SetSessionSearchParameters(FSessionSearchHandleEOSGS & SessionSearchHandle,TArray<FFindSessionsSearchFilter> Filters)
```

AST · строки 987–1006

```
989 Перебор — for (const FFindSessionsSearchFilter& Filter : Filters)
991   Объявляет — EOS_SessionSearch_SetParameterOptions Options = { };
992   Записывает в Options.ApiVersion значение 1
993   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_SETPARAMETER_API_LATEST, 1)
995   Записывает в Options.ComparisonOp значение ToServiceType(Filter.ComparisonOp)
997   Объявляет — FSessionAttributeConverter<ESessionAttributeConversionType::ToService> Parameter(Filter.Key, Filter.Value);
998   Записывает в Options.Parameter значение &Parameter.GetAttributeData()
1000   Объявляет — EOS_EResult ResultCode = EOS_SessionSearch_SetParameter(SessionSearchHandle.SearchHandle, &Options);
1001   Если (ResultCode != EOS_EResult::EOS_Success)
1003     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::SetSessionSearchParameters] EOS_SessionSearch_SetParameter failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548024"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchSessionId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1008 · function

```
void UE::Online::FSessionsEOSGS::SetSessionSearchSessionId(FSessionSearchHandleEOSGS & SessionSearchHandle,const FOnlineSessionId & SessionId)
```

AST · строки 1008–1022

```
1010 Объявляет — EOS_SessionSearch_SetSessionIdOptions Options = { };
1011 Записывает в Options.ApiVersion значение 1
1012 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_SETSESSIONID_API_LATEST, 1)
1014 Объявляет — const auto SessionIdUtf8 = StringCast<UTF8CHAR>(*ToString(SessionId));
1015 Записывает в Options.SessionId значение (const char*)SessionIdUtf8.Get()
1017 Объявляет — EOS_EResult ResultCode = EOS_SessionSearch_SetSessionId(SessionSearchHandle.SearchHandle, &Options);
1018 Если (ResultCode != EOS_EResult::EOS_Success)
1020   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::SetSessionSearchSessionId] EOS_SessionSearch_SetSessionId failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548025"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchTargetId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1024 · function

```
void UE::Online::FSessionsEOSGS::SetSessionSearchTargetId(FSessionSearchHandleEOSGS & SessionSearchHandle,const FAccountId & TargetAccountId)
```

AST · строки 1024–1036

```
1026 Объявляет — EOS_SessionSearch_SetTargetUserIdOptions Options = { };
1027 Записывает в Options.ApiVersion значение 1
1028 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_SETTARGETUSERID_API_LATEST, 1)
1029 Записывает в Options.TargetUserId значение GetProductUserIdChecked(TargetAccountId)
1031 Объявляет — EOS_EResult ResultCode = EOS_SessionSearch_SetTargetUserId(SessionSearchHandle.SearchHandle, &Options);
1032 Если (ResultCode != EOS_EResult::EOS_Success)
1034   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsEOSGS::SetSessionSearchTargetId] EOS_SessionSearch_SetTargetUserId failed with result [%ls]", *LexToString(ResultCode))
```

<a id="sym-548026"></a>

## UE::Online::FSessionsEOSGS::WriteSessionSearchHandle

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1038 · function

```
void UE::Online::FSessionsEOSGS::WriteSessionSearchHandle(FSessionSearchHandleEOSGS & SessionSearchHandle,const FFindSessions::Params & Params)
```

AST · строки 1038–1056

```
1040 Вызывает SetSessionSearchMaxResults(SessionSearchHandle, Params.MaxResults)
1042 Если (!Params.Filters.IsEmpty())
1044   Вызывает SetSessionSearchParameters(SessionSearchHandle, Params.Filters)
1047 Если (Params.SessionId.IsSet())
1049   Вызывает SetSessionSearchSessionId(SessionSearchHandle, Params.SessionId.GetValue())
1052 Если (Params.TargetUser.IsSet())
1054   Вызывает SetSessionSearchTargetId(SessionSearchHandle, Params.TargetUser.GetValue())
```

<a id="sym-548027"></a>

## UE::Online::FSessionsEOSGS::CreateSessionId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1058 · function

```
FOnlineSessionId UE::Online::FSessionsEOSGS::CreateSessionId(const FString & SessionId) const
```

AST · строки 1058–1061

```
1060 Возвращает FOnlineSessionIdRegistryEOSGS::GetRegistered(Services.GetServicesProvider()).BasicRegistry.FindOrAddHandle(SessionId)
```

<a id="sym-548028"></a>

## UE::Online::FSessionsEOSGS::CreateSessionInviteId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1063 · function

```
FSessionInviteId UE::Online::FSessionsEOSGS::CreateSessionInviteId(const FString & SessionInviteId) const
```

AST · строки 1063–1066

```
1065 Возвращает FOnlineSessionInviteIdRegistryEOSGS::GetRegistered(Services.GetServicesProvider()).BasicRegistry.FindOrAddHandle(SessionInviteId)
```

<a id="sym-548029"></a>

## UE::Online::FSessionsEOSGS::FindSessionsImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1068 · function

```
TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsEOSGS::FindSessionsImpl(const FFindSessions::Params & Params)
```

AST · строки 1068–1199

```
1071 Если (Params.bFindLANSessions)
1073   Возвращает FSessionsLAN::FindSessionsImpl(Params)
1077 Объявляет — TPromise<TOnlineResult<FFindSessions>> Promise;
1078 Объявляет — TFuture<TOnlineResult<FFindSessions>> Future = Promise.GetFuture();
1081 Объявляет — EOS_Sessions_CreateSessionSearchOptions CreateSessionSearchOptions = { };
1082 Записывает в CreateSessionSearchOptions.ApiVersion значение 1
1083 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_CREATESESSIONSEARCH_API_LATEST, 1)
1084 Записывает в CreateSessionSearchOptions.MaxSearchResults значение FMath::Clamp(Params.MaxResults, 0, EOS_SESSIONS_MAX_SEARCH_RESULTS)
1086 Объявляет — EOS_HSessionSearch SearchHandle = nullptr;
1087 Объявляет — EOS_EResult ResultCode = EOS_Sessions_CreateSessionSearch(SessionsHandle, &CreateSessionSearchOptions, &SearchHandle);
1088 Если (ResultCode != EOS_EResult::EOS_Success)
1090   Вызывает UE_LOGF(LogOnlineServices, Error, "[FSessionsEOSGS::FindSessions] EOS_Sessions_CreateSessionSearch failed with result [%ls]", *LexToString(ResultCode))
1092   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(ResultCode))
1093   Возвращает Future
1096 Объявляет — const TSharedRef<FSessionSearchHandleEOSGS>& CurrentSessionSearchHandleEOSGS = CurrentSessionSearchHandleEOSGSUserMap.Emplace(Params.LocalAccountId, MakeShared<FSessionSearchHandleEOSGS>(SearchHandle));
1099 Вызывает SearchResultsUserMap.FindOrAdd(Params.LocalAccountId).Reset()
1100 Вызывает CurrentSessionSearchPromisesUserMap.Emplace(Params.LocalAccountId, MoveTemp(Promise))
1103 Вызывает WriteSessionSearchHandle(*CurrentSessionSearchHandleEOSGS, Params)
1105 Объявляет — EOS_SessionSearch_FindOptions FindOptions = { };
1106 Записывает в FindOptions.ApiVersion значение 2
1107 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_FIND_API_LATEST, 2)
1108 Записывает в FindOptions.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
1110 Вызывает EOS_Async(EOS_SessionSearch_Find, CurrentSessionSearchHandleEOSGS->SearchHandle, FindOptions, [this, Params](const EOS_SessionSearch_FindCallbackInfo* FindCallbackInfoResult) mutable { TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId); if (FindCallbackInfoResult->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_SessionSearch_Find failed with result [%ls]", *LexToString(FindCallbackInfoResult->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(FindCallbackInfoResult->ResultCode)); CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId); return; } const TSharedRef<FSessionSearchHandleEOSGS>& CurrentSessionSearchHandleEOSGS = CurrentSessionSearchHandleEOSGSUserMap.FindChecked(Params.LocalAccountId); // For a successful session, we'll get the search results EOS_SessionSearch_GetSearchResultCountOptions GetSearchResultCountOptions = { }; GetSearchResultCountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_GETSEARCHRESULTCOUNT_API_LATEST, 1); int32 NumSearchResults = EOS_SessionSearch_GetSearchResultCount(CurrentSessionSearchHandleEOSGS->SearchHandle, &GetSearchResultCountOptions); EOS_SessionSearch_CopySearchResultByIndexOptions CopySearchResultByIndexOptions = { }; CopySearchResultByIndexOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_COPYSEARCHRESULTBYINDEX_API_LATEST, 1); TArray<TFuture<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>> PendingSessionsBuilt; for (int32 Index = 0; Index < NumSearchResults; Index++) { EOS_HSessionDetails SessionDetailsHandle = nullptr; CopySearchResultByIndexOptions.SessionIndex = Index; EOS_EResult CopySearchResultByIndexResult = EOS_SessionSearch_CopySearchResultByIndex(CurrentSessionSearchHandleEOSGS->SearchHandle, &CopySearchResultByIndexOptions, &SessionDetailsHandle); if (CopySearchResultByIndexResult == EOS_EResult::EOS_Success) { TSharedRef<TPromise<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>> BuildSessionPromise = MakeShared<TPromise<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>>(); BuildSessionFromDetailsHandle({ Params.LocalAccountId, MakeShared<FSessionDetailsHandleEOSGS>(SessionDetailsHandle) }) .OnComplete([this, BuildSessionPromise](const TOnlineResult<FBuildSessionFromDetailsHandle>& Result) mutable { if (Result.IsOk()) { AddSearchResult(Result.GetOkValue().Session, Result.GetOkValue().LocalAccountId); BuildSessionPromise->EmplaceValue(Result.GetOkValue()); } else { BuildSessionPromise->EmplaceValue(Result.GetErrorValue()); } }); PendingSessionsBuilt.Add(BuildSessionPromise->GetFuture()); } else { UE_LOGF(LogOnlineServices, Error, "[FSessionsEOSGS::FindSessions] EOS_SessionSearch_CopySearchResultByIndex failed for index [%d] with result [%ls]", Index, *LexToString(CopySearchResultByIndexResult)); Promise.EmplaceValue(Errors::FromEOSResult(CopySearchResultByIndexResult)); return; } } WhenAll(MoveTemp(PendingSessionsBuilt)) .Next([this, Params](TArray<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>&& Results) mutable { TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId); for (TDefaultErrorResult<FBuildSessionFromDetailsHandle>& Result : Results) { if (Result.IsError()) { // Store first encountered error to return as result. Promise.EmplaceValue(MoveTemp(Result.GetErrorValue())); CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId); return; } } TArray<FOnlineSessionId>& SearchResults = SearchResultsUserMap.FindChecked(Params.LocalAccountId); Promise.EmplaceValue(FFindSessions::Result{ SearchResults }); CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId); }); })
1198 Возвращает Future
```

<a id="sym-548030"></a>

## UE::Online::FSessionsEOSGS::FindSessionsImpl::__anona547d9ca0c02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1112 · function

```
UE::Online::FSessionsEOSGS::FindSessionsImpl::__anona547d9ca0c02(const EOS_SessionSearch_FindCallbackInfo* FindCallbackInfoResult)
```

Лямбда AST · строки 1112–1196

```
1111 Захват лямбды — [this, Params]
1113 Объявляет — TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId);
1115 Если (FindCallbackInfoResult->ResultCode != EOS_EResult::EOS_Success)
1117   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_SessionSearch_Find failed with result [%ls]", *LexToString(FindCallbackInfoResult->ResultCode))
1118   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(FindCallbackInfoResult->ResultCode))
1119   Вызывает CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId)
1120   Вызывает CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId)
1121   Завершает вызов без значения
1124 Объявляет — const TSharedRef<FSessionSearchHandleEOSGS>& CurrentSessionSearchHandleEOSGS = CurrentSessionSearchHandleEOSGSUserMap.FindChecked(Params.LocalAccountId);
1127 Объявляет — EOS_SessionSearch_GetSearchResultCountOptions GetSearchResultCountOptions = { };
1128 Записывает в GetSearchResultCountOptions.ApiVersion значение 1
1129 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_GETSEARCHRESULTCOUNT_API_LATEST, 1)
1130 Объявляет — int32 NumSearchResults = EOS_SessionSearch_GetSearchResultCount(CurrentSessionSearchHandleEOSGS->SearchHandle, &GetSearchResultCountOptions);
1132 Объявляет — EOS_SessionSearch_CopySearchResultByIndexOptions CopySearchResultByIndexOptions = { };
1133 Записывает в CopySearchResultByIndexOptions.ApiVersion значение 1
1134 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONSEARCH_COPYSEARCHRESULTBYINDEX_API_LATEST, 1)
1136 Объявляет — TArray<TFuture<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>> PendingSessionsBuilt;
1138 Цикл — for (int32 Index = 0; Index < NumSearchResults; Index++)
1140   Объявляет — EOS_HSessionDetails SessionDetailsHandle = nullptr;
1142   Записывает в CopySearchResultByIndexOptions.SessionIndex значение Index
1143   Объявляет — EOS_EResult CopySearchResultByIndexResult = EOS_SessionSearch_CopySearchResultByIndex(CurrentSessionSearchHandleEOSGS->SearchHandle, &CopySearchResultByIndexOptions, &SessionDetailsHandle);
1144   Если (CopySearchResultByIndexResult == EOS_EResult::EOS_Success)
1146     Объявляет — TSharedRef<TPromise<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>> BuildSessionPromise = MakeShared<TPromise<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>>();
1147     Вызывает BuildSessionFromDetailsHandle({ Params.LocalAccountId, MakeShared<FSessionDetailsHandleEOSGS>(SessionDetailsHandle) }) .OnComplete([this, BuildSessionPromise](const TOnlineResult<FBuildSessionFromDetailsHandle>& Result) mutable { if (Result.IsOk()) { AddSearchResult(Result.GetOkValue().Session, Result.GetOkValue().LocalAccountId); BuildSessionPromise->EmplaceValue(Result.GetOkValue()); } else { BuildSessionPromise->EmplaceValue(Result.GetErrorValue()); } })
1162     Вызывает PendingSessionsBuilt.Add(BuildSessionPromise->GetFuture())
1164   Иначе
1166     Вызывает UE_LOGF(LogOnlineServices, Error, "[FSessionsEOSGS::FindSessions] EOS_SessionSearch_CopySearchResultByIndex failed for index [%d] with result [%ls]", Index, *LexToString(CopySearchResultByIndexResult))
1168     Вызывает Promise.EmplaceValue(Errors::FromEOSResult(CopySearchResultByIndexResult))
1169     Завершает вызов без значения
1173 Вызывает WhenAll(MoveTemp(PendingSessionsBuilt)) .Next([this, Params](TArray<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>&& Results) mutable { TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId); for (TDefaultErrorResult<FBuildSessionFromDetailsHandle>& Result : Results) { if (Result.IsError()) { // Store first encountered error to return as result. Promise.EmplaceValue(MoveTemp(Result.GetErrorValue())); CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId); return; } } TArray<FOnlineSessionId>& SearchResults = SearchResultsUserMap.FindChecked(Params.LocalAccountId); Promise.EmplaceValue(FFindSessions::Result{ SearchResults }); CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId); })
```

<a id="sym-548031"></a>

## UE::Online::FSessionsEOSGS::FindSessionsImpl::__anona547d9ca0c02::__anona547d9ca0d02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1149 · function

```
UE::Online::FSessionsEOSGS::FindSessionsImpl::__anona547d9ca0c02::__anona547d9ca0d02(const TOnlineResult<FBuildSessionFromDetailsHandle>& Result)
```

Лямбда AST · строки 1149–1160

```
1148 Захват лямбды — [this, BuildSessionPromise]
1150 Если (Result.IsOk())
1152   Вызывает AddSearchResult(Result.GetOkValue().Session, Result.GetOkValue().LocalAccountId)
1154   Вызывает BuildSessionPromise->EmplaceValue(Result.GetOkValue())
1156 Иначе
1158   Вызывает BuildSessionPromise->EmplaceValue(Result.GetErrorValue())
```

<a id="sym-548032"></a>

## UE::Online::FSessionsEOSGS::FindSessionsImpl::__anona547d9ca0c02::__anona547d9ca0e02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1175 · function

```
UE::Online::FSessionsEOSGS::FindSessionsImpl::__anona547d9ca0c02::__anona547d9ca0e02(TArray<TDefaultErrorResult<FBuildSessionFromDetailsHandle>>&& Results)
```

Лямбда AST · строки 1175–1195

```
1174 Захват лямбды — [this, Params]
1176 Объявляет — TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId);
1178 Перебор — for (TDefaultErrorResult<FBuildSessionFromDetailsHandle>& Result : Results)
1180   Если (Result.IsError())
1183     Вызывает Promise.EmplaceValue(MoveTemp(Result.GetErrorValue()))
1184     Вызывает CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId)
1185     Вызывает CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId)
1186     Завершает вызов без значения
1190 Объявляет — TArray<FOnlineSessionId>& SearchResults = SearchResultsUserMap.FindChecked(Params.LocalAccountId);
1192 Вызывает Promise.EmplaceValue(FFindSessions::Result{ SearchResults })
1193 Вызывает CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId)
1194 Вызывает CurrentSessionSearchHandleEOSGSUserMap.Remove(Params.LocalAccountId)
```

<a id="sym-548033"></a>

## UE::Online::FSessionsEOSGS::JoinSessionImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1201 · function

```
TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsEOSGS::JoinSessionImpl(const FJoinSession::Params & Params)
```

AST · строки 1201–1284

```
1203 Объявляет — TPromise<TOnlineResult<FJoinSession>> Promise;
1204 Объявляет — TFuture<TOnlineResult<FJoinSession>> Future = Promise.GetFuture();
1206 Объявляет — TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId });
1207 Если (GetSessionByIdResult.IsError())
1210   Если (FOnlineSessionIdRegistryEOSGS::GetRegistered(Services.GetServicesProvider()).IsSessionIdExpired(Params.SessionId))
1212     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%ls] SessionId parameter [%ls] is expired. Please call FindSessions to get an updated list of available sessions ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
1215   Вызывает Promise.EmplaceValue(GetSessionByIdResult.GetErrorValue())
1216   Возвращает Future
1219 Объявляет — const TSharedRef<const ISession>& FoundSession = GetSessionByIdResult.GetOkValue().Session;
1222 Если (FoundSession->GetSessionInfo().bIsLANSession)
1224   Возвращает FSessionsLAN::JoinSessionImpl(Params)
1230 Объявляет — EOS_Sessions_JoinSessionOptions JoinSessionOptions = { };
1231 Записывает в JoinSessionOptions.ApiVersion значение 2
1232 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_JOINSESSION_API_LATEST, 2)
1234 Записывает в JoinSessionOptions.bPresenceEnabled значение Params.bPresenceEnabled
1236 Записывает в JoinSessionOptions.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
1238 Объявляет — const FTCHARToUTF8 SessionNameUtf8(*Params.SessionName.ToString());
1239 Записывает в JoinSessionOptions.SessionName значение SessionNameUtf8.Get()
1241 Объявляет — const FSessionEOSGS& SessionEOSGS = FSessionEOSGS::Cast(*FoundSession);
1242 Записывает в JoinSessionOptions.SessionHandle значение SessionEOSGS.SessionDetailsHandle->SessionDetailsHandle
1244 Вызывает EOS_Async(EOS_Sessions_JoinSession, SessionsHandle, JoinSessionOptions, [this, Promise = MoveTemp(Promise), Params](const EOS_Sessions_JoinSessionCallbackInfo* Result) mutable { if (Result->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_JoinSession failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId }); if (GetSessionByIdResult.IsError()) { // If no result is found, the id might be expired, which we should notify if (FOnlineSessionIdRegistryEOSGS::GetRegistered(Services.GetServicesProvider()).IsSessionIdExpired(Params.SessionId)) { UE_LOGF(LogOnlineServices, Warning, "[%ls] SessionId parameter [%ls] is expired. Please call FindSessions to get an updated list of available sessions ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId)); } Promise.EmplaceValue(MoveTemp(GetSessionByIdResult.GetErrorValue())); return; } const TSharedRef<const ISession>& FoundSession = GetSessionByIdResult.GetOkValue().Session; AddSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled); // After successfully joining a session, we'll remove all related invites if any are found ClearSessionInvitesForSession(Params.LocalAccountId, FoundSession->GetSessionId()); Promise.EmplaceValue(FJoinSession::Result{ }); FSessionJoined Event = { { Params.LocalAccountId }, FoundSession->GetSessionId() }; SessionEvents.OnSessionJoined.Broadcast(Event); // A successful join allows the client to server travel, after which AddSessionMember will be called by the engine })
1283 Возвращает Future
```

<a id="sym-548034"></a>

## UE::Online::FSessionsEOSGS::JoinSessionImpl::__anona547d9ca0f02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1246 · function

```
UE::Online::FSessionsEOSGS::JoinSessionImpl::__anona547d9ca0f02(const EOS_Sessions_JoinSessionCallbackInfo* Result)
```

Лямбда AST · строки 1246–1281

```
1245 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
1247 Если (Result->ResultCode != EOS_EResult::EOS_Success)
1249   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_JoinSession failed with result [%ls]", *LexToString(Result->ResultCode))
1250   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
1251   Завершает вызов без значения
1254 Объявляет — TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId });
1255 Если (GetSessionByIdResult.IsError())
1258   Если (FOnlineSessionIdRegistryEOSGS::GetRegistered(Services.GetServicesProvider()).IsSessionIdExpired(Params.SessionId))
1260     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%ls] SessionId parameter [%ls] is expired. Please call FindSessions to get an updated list of available sessions ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
1263   Вызывает Promise.EmplaceValue(MoveTemp(GetSessionByIdResult.GetErrorValue()))
1264   Завершает вызов без значения
1267 Объявляет — const TSharedRef<const ISession>& FoundSession = GetSessionByIdResult.GetOkValue().Session;
1269 Вызывает AddSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled)
1272 Вызывает ClearSessionInvitesForSession(Params.LocalAccountId, FoundSession->GetSessionId())
1274 Вызывает Promise.EmplaceValue(FJoinSession::Result{ })
1276 Объявляет — FSessionJoined Event = { { Params.LocalAccountId }, FoundSession->GetSessionId() };
1278 Вызывает SessionEvents.OnSessionJoined.Broadcast(Event)
```

<a id="sym-548035"></a>

## UE::Online::FSessionsEOSGS::CheckState

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1286 · function

```
TOptional<FOnlineError> UE::Online::FSessionsEOSGS::CheckState(const FJoinSession::Params & Params) const
```

AST · строки 1286–1313

```
1288 Если (TOptional<FOnlineError> BaseCheck = Super::CheckState(Params))
1290   Возвращает BaseCheck
1293 Объявляет — TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId });
1294 Если (GetSessionByIdResult.IsOk())
1296   Объявляет — const TSharedRef<const ISession>& FoundSession = GetSessionByIdResult.GetOkValue().Session;
1299   Объявляет — const FSessionEOSGS& SessionEOSGS = FSessionEOSGS::Cast(*FoundSession);
1300   Если (!FoundSession->GetSessionInfo().bIsLANSession && !SessionEOSGS.SessionDetailsHandle.IsValid())
1302     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%ls] Could not join session with invalid session details handle in session with id [%ls]", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
1304     Возвращает TOptional<FOnlineError>(Errors::InvalidState())
1307 Иначе
1309   Возвращает TOptional<FOnlineError>(GetSessionByIdResult.GetErrorValue())
1312 Возвращает TOptional<FOnlineError>()
```

<a id="sym-548036"></a>

## UE::Online::FSessionsEOSGS::BuildSessionFromInvite

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1315 · function

```
TOnlineAsyncOpHandle<FBuildSessionFromDetailsHandle> UE::Online::FSessionsEOSGS::BuildSessionFromInvite(const FAccountId & LocalAccountId,const FString & InInviteId)
```

AST · строки 1315–1338

```
1317 Объявляет — EOS_Sessions_CopySessionHandleByInviteIdOptions CopySessionHandleByInviteIdOptions = { };
1318 Записывает в CopySessionHandleByInviteIdOptions.ApiVersion значение 1
1319 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_COPYSESSIONHANDLEBYINVITEID_API_LATEST, 1)
1321 Объявляет — const FTCHARToUTF8 InviteIdUtf8(*InInviteId);
1322 Записывает в CopySessionHandleByInviteIdOptions.InviteId значение InviteIdUtf8.Get()
1324 Объявляет — EOS_HSessionDetails SessionDetailsHandle;
1325 Объявляет — EOS_EResult CopySessionHandleByInviteIdResult = EOS_Sessions_CopySessionHandleByInviteId(SessionsHandle, &CopySessionHandleByInviteIdOptions, &SessionDetailsHandle);
1326 Если (CopySessionHandleByInviteIdResult == EOS_EResult::EOS_Success)
1328   Возвращает BuildSessionFromDetailsHandle({ LocalAccountId, MakeShared<FSessionDetailsHandleEOSGS>(SessionDetailsHandle) })
1330 Иначе
1332   Вызывает UE_LOGF(LogOnlineServices, Error, "[FSessionsEOSGS::BuildSessionFromInvite] EOS_Sessions_CopySessionHandleByInviteId failed with result [%ls]", *LexToString(CopySessionHandleByInviteIdResult))
1334   Объявляет — TOnlineAsyncOpPtr<FBuildSessionFromDetailsHandle> Operation;
1335   Вызывает Operation->SetError(Errors::FromEOSResult(CopySessionHandleByInviteIdResult))
1336   Возвращает Operation->GetHandle()
```

<a id="sym-548037"></a>

## UE::Online::FSessionsEOSGS::BuildSessionFromUIEvent

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1340 · function

```
TOnlineAsyncOpHandle<FBuildSessionFromDetailsHandle> UE::Online::FSessionsEOSGS::BuildSessionFromUIEvent(const FAccountId & LocalAccountId,const EOS_UI_EventId & UIEventId)
```

AST · строки 1340–1362

```
1342 Объявляет — EOS_Sessions_CopySessionHandleByUiEventIdOptions CopySessionHandleByUiEventIdOptions = { };
1343 Записывает в CopySessionHandleByUiEventIdOptions.ApiVersion значение 1
1344 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_COPYSESSIONHANDLEBYUIEVENTID_API_LATEST, 1)
1346 Записывает в CopySessionHandleByUiEventIdOptions.UiEventId значение UIEventId
1348 Объявляет — EOS_HSessionDetails SessionDetailsHandle;
1349 Объявляет — EOS_EResult CopySessionHandleByUiEventIdResult = EOS_Sessions_CopySessionHandleByUiEventId(SessionsHandle, &CopySessionHandleByUiEventIdOptions, &SessionDetailsHandle);
1350 Если (CopySessionHandleByUiEventIdResult == EOS_EResult::EOS_Success)
1352   Возвращает BuildSessionFromDetailsHandle({ LocalAccountId, MakeShared<FSessionDetailsHandleEOSGS>(SessionDetailsHandle) })
1354 Иначе
1356   Вызывает UE_LOGF(LogOnlineServices, Error, "[FSessionsEOSGS::BuildSessionFromUIEvent] EOS_Sessions_CopySessionHandleByUiEventId failed with result [%ls]", *LexToString(CopySessionHandleByUiEventIdResult))
1358   Объявляет — TOnlineAsyncOpPtr<FBuildSessionFromDetailsHandle> Operation;
1359   Вызывает Operation->SetError(Errors::FromEOSResult(CopySessionHandleByUiEventIdResult))
1360   Возвращает Operation->GetHandle()
```

<a id="sym-548038"></a>

## UE::Online::GetProductUserIdsFromEOSGSSession

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1364 · function

```
TResult<TArray<EOS_ProductUserId>,FOnlineError> UE::Online::GetProductUserIdsFromEOSGSSession(const EOS_HSessionDetails & SessionDetailsHandle)
```

AST · строки 1364–1388

```
1366 Объявляет — TArray<EOS_ProductUserId> Result;
1387 Возвращает TResult<TArray<EOS_ProductUserId>, FOnlineError>(MoveTemp(Result))
```

<a id="sym-548039"></a>

## UE::Online::FSessionsEOSGS::BuildSessionFromDetailsHandle

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1390 · function

```
TOnlineAsyncOpHandle<FBuildSessionFromDetailsHandle> UE::Online::FSessionsEOSGS::BuildSessionFromDetailsHandle(FBuildSessionFromDetailsHandle::Params && Params)
```

AST · строки 1390–1416

```
1392 Объявляет — TOnlineAsyncOpRef<FBuildSessionFromDetailsHandle> Op = GetOp<FBuildSessionFromDetailsHandle>(MoveTemp(Params));
1393 Объявляет — const FBuildSessionFromDetailsHandle::Params& OpParams = Op->GetParams();
1396 Объявляет — TResult<TArray<EOS_ProductUserId>, FOnlineError> GetIdsResult = GetProductUserIdsFromEOSGSSession(Params.SessionDetailsHandleEOSGS->SessionDetailsHandle);
1398 Если (GetIdsResult.IsOk())
1400   Вызывает Services.Get<IEpicProductUserIdResolver>()->ResolveAccountIds(Params.LocalAccountId, GetIdsResult.GetOkValue()) .Next([this, WeakOp = Op->AsWeak(), Params = MoveTemp(Params)](TArray<FAccountId> ResolvedAccountIds) mutable { if (TOnlineAsyncOpPtr<FBuildSessionFromDetailsHandle> StrongOp = WeakOp.Pin()) { // After all the ids are resolved, we can build the session safely StrongOp->SetResult(FBuildSessionFromDetailsHandle::Result{ StrongOp->GetParams().LocalAccountId, MakeShared<FSessionEOSGS>(*this, Params.SessionDetailsHandleEOSGS) }); } })
1410 Иначе
1412   Вызывает Op->SetError(MoveTemp(GetIdsResult.GetErrorValue()))
1415 Возвращает Op->GetHandle()
```

<a id="sym-548040"></a>

## UE::Online::FSessionsEOSGS::BuildSessionFromDetailsHandle::__anona547d9ca1002

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1402 · function

```
UE::Online::FSessionsEOSGS::BuildSessionFromDetailsHandle::__anona547d9ca1002(TArray<FAccountId> ResolvedAccountIds)
```

Лямбда AST · строки 1402–1408

```
1401 Захват лямбды — [this, WeakOp = Op->AsWeak(), Params = MoveTemp(Params)]
1403 Если (TOnlineAsyncOpPtr<FBuildSessionFromDetailsHandle> StrongOp = WeakOp.Pin())
1406   Вызывает StrongOp->SetResult(FBuildSessionFromDetailsHandle::Result{ StrongOp->GetParams().LocalAccountId, MakeShared<FSessionEOSGS>(*this, Params.SessionDetailsHandleEOSGS) })
```

<a id="sym-548041"></a>

## UE::Online::FSessionsEOSGS::SendSessionInviteImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1418 · function

```
TFuture<TOnlineResult<FSendSessionInvite>> UE::Online::FSessionsEOSGS::SendSessionInviteImpl(const FSendSessionInvite::Params & Params)
```

AST · строки 1418–1464

```
1420 Объявляет — TPromise<TOnlineResult<FSendSessionInvite>> Promise;
1421 Объявляет — TFuture<TOnlineResult<FSendSessionInvite>> Future = Promise.GetFuture();
1423 Объявляет — TArray<TFuture<TDefaultErrorResult<FSendSingleSessionInviteImpl>>> PendingSessionInvites;
1424 Перебор — for (const FAccountId& TargetAccountId : Params.TargetUsers)
1426   Объявляет — FSendSingleSessionInviteImpl::Params FSendSingleSessionInviteParams;
1427   Записывает в FSendSingleSessionInviteParams.LocalAccountId значение Params.LocalAccountId
1428   Записывает в FSendSingleSessionInviteParams.SessionName значение Params.SessionName
1429   Записывает в FSendSingleSessionInviteParams.TargetAccountId значение TargetAccountId
1431   Объявляет — TPromise<TDefaultErrorResult<FSendSingleSessionInviteImpl>> SessionInvitePromise;
1432   Вызывает PendingSessionInvites.Emplace(SessionInvitePromise.GetFuture())
1434   Вызывает SendSingleSessionInviteImpl(MoveTemp(FSendSingleSessionInviteParams)) .Next([SessionInvitePromise = MoveTemp(SessionInvitePromise)](TDefaultErrorResult<FSendSingleSessionInviteImpl>&& Result) mutable { if (Result.IsOk()) { SessionInvitePromise.EmplaceValue(MoveTemp(Result.GetOkValue())); } else { SessionInvitePromise.EmplaceValue(MoveTemp(Result.GetErrorValue())); } })
1448 Вызывает WhenAll(MoveTemp(PendingSessionInvites)) .Next([Promise = MoveTemp(Promise)](TArray<TDefaultErrorResult<FSendSingleSessionInviteImpl>>&& Results) mutable { for (TDefaultErrorResult<FSendSingleSessionInviteImpl>& Result : Results) { if (Result.IsError()) { Promise.EmplaceValue(MoveTemp(Result.GetErrorValue())); return; } } Promise.EmplaceValue(FSendSessionInvite::Result{ }); })
1463 Возвращает Future
```

<a id="sym-548042"></a>

## UE::Online::FSessionsEOSGS::SendSessionInviteImpl::__anona547d9ca1102

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1436 · function

```
UE::Online::FSessionsEOSGS::SendSessionInviteImpl::__anona547d9ca1102(TDefaultErrorResult<FSendSingleSessionInviteImpl>&& Result)
```

Лямбда AST · строки 1436–1445

```
1435 Захват лямбды — [SessionInvitePromise = MoveTemp(SessionInvitePromise)]
1437 Если (Result.IsOk())
1439   Вызывает SessionInvitePromise.EmplaceValue(MoveTemp(Result.GetOkValue()))
1441 Иначе
1443   Вызывает SessionInvitePromise.EmplaceValue(MoveTemp(Result.GetErrorValue()))
```

<a id="sym-548043"></a>

## UE::Online::FSessionsEOSGS::SendSessionInviteImpl::__anona547d9ca1202

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1450 · function

```
UE::Online::FSessionsEOSGS::SendSessionInviteImpl::__anona547d9ca1202(TArray<TDefaultErrorResult<FSendSingleSessionInviteImpl>>&& Results)
```

Лямбда AST · строки 1450–1461

```
1449 Захват лямбды — [Promise = MoveTemp(Promise)]
1451 Перебор — for (TDefaultErrorResult<FSendSingleSessionInviteImpl>& Result : Results)
1453   Если (Result.IsError())
1455     Вызывает Promise.EmplaceValue(MoveTemp(Result.GetErrorValue()))
1456     Завершает вызов без значения
1460 Вызывает Promise.EmplaceValue(FSendSessionInvite::Result{ })
```

<a id="sym-548044"></a>

## UE::Online::FSessionsEOSGS::RejectSessionInviteImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1466 · function

```
TFuture<TOnlineResult<FRejectSessionInvite>> UE::Online::FSessionsEOSGS::RejectSessionInviteImpl(const FRejectSessionInvite::Params & Params)
```

AST · строки 1466–1500

```
1468 Объявляет — TPromise<TOnlineResult<FRejectSessionInvite>> Promise;
1469 Объявляет — TFuture<TOnlineResult<FRejectSessionInvite>> Future = Promise.GetFuture();
1471 Объявляет — EOS_Sessions_RejectInviteOptions RejectInviteOptions = { };
1472 Записывает в RejectInviteOptions.ApiVersion значение 1
1473 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_REJECTINVITE_API_LATEST, 1)
1475 Записывает в RejectInviteOptions.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
1477 Объявляет — const FString& InviteIdStr = FOnlineSessionInviteIdRegistryEOSGS::GetRegistered(Services.GetServicesProvider()).BasicRegistry.FindIdValue(Params.SessionInviteId);
1478 Объявляет — const FTCHARToUTF8 InviteIdUtf8(*InviteIdStr);
1479 Записывает в RejectInviteOptions.InviteId значение InviteIdUtf8.Get()
1481 Вызывает EOS_Async(EOS_Sessions_RejectInvite, SessionsHandle, RejectInviteOptions, [this, Promise = MoveTemp(Promise), Params](const EOS_Sessions_RejectInviteCallbackInfo* Result) mutable { if (Result->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_RejectInvite failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } if (TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>* UserMap = SessionInvitesUserMap.Find(Params.LocalAccountId)) { UserMap->Remove(Params.SessionInviteId); } Promise.EmplaceValue(FRejectSessionInvite::Result{ }); })
1499 Возвращает Future
```

<a id="sym-548045"></a>

## UE::Online::FSessionsEOSGS::RejectSessionInviteImpl::__anona547d9ca1302

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1483 · function

```
UE::Online::FSessionsEOSGS::RejectSessionInviteImpl::__anona547d9ca1302(const EOS_Sessions_RejectInviteCallbackInfo* Result)
```

Лямбда AST · строки 1483–1497

```
1482 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
1484 Если (Result->ResultCode != EOS_EResult::EOS_Success)
1486   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_RejectInvite failed with result [%ls]", *LexToString(Result->ResultCode))
1487   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
1488   Завершает вызов без значения
1491 Если (TMap<FSessionInviteId, TSharedRef<FSessionInviteCommon>>* UserMap = SessionInvitesUserMap.Find(Params.LocalAccountId))
1493   Вызывает UserMap->Remove(Params.SessionInviteId)
1496 Вызывает Promise.EmplaceValue(FRejectSessionInvite::Result{ })
```

<a id="sym-548046"></a>

## UE::Online::FSessionsEOSGS::AddSessionMemberImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1502 · function

```
TFuture<TOnlineResult<FAddSessionMember>> UE::Online::FSessionsEOSGS::AddSessionMemberImpl(const FAddSessionMember::Params & Params)
```

AST · строки 1502–1542

```
1505 Объявляет — TOnlineResult<FGetSessionByName> Result = GetSessionByName({ Params.SessionName });
1506 Если (Result.IsOk() && Result.GetOkValue().Session->GetSessionInfo().bIsLANSession)
1508   Возвращает FSessionsLAN::AddSessionMemberImpl(Params)
1513 Объявляет — TPromise<TOnlineResult<FAddSessionMember>> Promise;
1514 Объявляет — TFuture<TOnlineResult<FAddSessionMember>> Future = Promise.GetFuture();
1516 Объявляет — EOS_Sessions_RegisterPlayersOptions Options = { };
1517 Записывает в Options.ApiVersion значение 3
1518 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_REGISTERPLAYERS_API_LATEST, 3)
1520 Записывает в Options.PlayersToRegisterCount значение 1
1522 Объявляет — TArray<EOS_ProductUserId> PlayersToRegister = { GetProductUserIdChecked(Params.LocalAccountId) };
1523 Записывает в Options.PlayersToRegister значение PlayersToRegister.GetData()
1525 Объявляет — const FTCHARToUTF8 SessionNameUtf8(*Params.SessionName.ToString());
1526 Записывает в Options.SessionName значение SessionNameUtf8.Get()
1528 Вызывает EOS_Async(EOS_Sessions_RegisterPlayers, SessionsHandle, Options, [this, Promise = MoveTemp(Promise), Params](const EOS_Sessions_RegisterPlayersCallbackInfo* Result) mutable { if (Result->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_RegisterPlayers failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } Promise.EmplaceValue(AddSessionMemberInternal(Params)); })
1541 Возвращает Future
```

<a id="sym-548047"></a>

## UE::Online::FSessionsEOSGS::AddSessionMemberImpl::__anona547d9ca1402

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1530 · function

```
UE::Online::FSessionsEOSGS::AddSessionMemberImpl::__anona547d9ca1402(const EOS_Sessions_RegisterPlayersCallbackInfo* Result)
```

Лямбда AST · строки 1530–1539

```
1529 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
1531 Если (Result->ResultCode != EOS_EResult::EOS_Success)
1533   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_RegisterPlayers failed with result [%ls]", *LexToString(Result->ResultCode))
1534   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
1535   Завершает вызов без значения
1538 Вызывает Promise.EmplaceValue(AddSessionMemberInternal(Params))
```

<a id="sym-548048"></a>

## UE::Online::FSessionsEOSGS::RemoveSessionMemberImpl

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1544 · function

```
TFuture<TOnlineResult<FRemoveSessionMember>> UE::Online::FSessionsEOSGS::RemoveSessionMemberImpl(const FRemoveSessionMember::Params & Params)
```

AST · строки 1544–1585

```
1547 Объявляет — TOnlineResult<FGetSessionByName> Result = GetSessionByName({ Params.SessionName });
1548 Если (Result.IsOk() && Result.GetOkValue().Session->GetSessionInfo().bIsLANSession)
1550   Возвращает FSessionsLAN::RemoveSessionMemberImpl(Params)
1555 Объявляет — TPromise<TOnlineResult<FRemoveSessionMember>> Promise;
1556 Объявляет — TFuture<TOnlineResult<FRemoveSessionMember>> Future = Promise.GetFuture();
1559 Объявляет — EOS_Sessions_UnregisterPlayersOptions Options = { };
1560 Записывает в Options.ApiVersion значение 2
1561 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_UNREGISTERPLAYERS_API_LATEST, 2)
1563 Записывает в Options.PlayersToUnregisterCount значение 1
1565 Объявляет — TArray<EOS_ProductUserId> PlayersToUnregister{ GetProductUserIdChecked(Params.LocalAccountId) };
1566 Записывает в Options.PlayersToUnregister значение PlayersToUnregister.GetData()
1568 Объявляет — const FTCHARToUTF8 SessionNameUtf8(*Params.SessionName.ToString());
1569 Записывает в Options.SessionName значение SessionNameUtf8.Get()
1571 Вызывает EOS_Async(EOS_Sessions_UnregisterPlayers, SessionsHandle, Options, [this, Promise = MoveTemp(Promise), Params](const EOS_Sessions_UnregisterPlayersCallbackInfo* Result) mutable { if (Result->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_UnregisterPlayers failed with result [%ls]", *LexToString(Result->ResultCode)); Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode)); return; } Promise.EmplaceValue(RemoveSessionMemberInternal(Params)); })
1584 Возвращает Future
```

<a id="sym-548049"></a>

## UE::Online::FSessionsEOSGS::RemoveSessionMemberImpl::__anona547d9ca1502

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1573 · function

```
UE::Online::FSessionsEOSGS::RemoveSessionMemberImpl::__anona547d9ca1502(const EOS_Sessions_UnregisterPlayersCallbackInfo* Result)
```

Лямбда AST · строки 1573–1582

```
1572 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
1574 Если (Result->ResultCode != EOS_EResult::EOS_Success)
1576   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Sessions_UnregisterPlayers failed with result [%ls]", *LexToString(Result->ResultCode))
1577   Вызывает Promise.EmplaceValue(Errors::FromEOSResult(Result->ResultCode))
1578   Завершает вызов без значения
1581 Вызывает Promise.EmplaceValue(RemoveSessionMemberInternal(Params))
```

<a id="sym-548050"></a>

## UE::Online::FSessionsEOSGS::AppendSessionToPacket

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1589 · function

```
void UE::Online::FSessionsEOSGS::AppendSessionToPacket(FNboSerializeToBuffer & Packet,const FSessionLAN & Session)
```

AST · строки 1589–1598

```
1591 Объявляет — using namespace NboSerializerLANSvc;
1592 Объявляет — using namespace NboSerializerEOSGSSvc;
1594 Вызывает SerializeToBuffer(Packet, Session)
1595 Вызывает SerializeToBuffer(Packet, Session.OwnerAccountId)
1596 Вызывает SerializeToBuffer(Packet, Session.SessionInfo.SessionId)
1597 Вызывает SerializeToBuffer(Packet, Session.SessionMembers)
```

<a id="sym-548051"></a>

## UE::Online::FSessionsEOSGS::ReadSessionFromPacket

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1600 · function

```
void UE::Online::FSessionsEOSGS::ReadSessionFromPacket(FNboSerializeFromBuffer & Packet,FSessionLAN & Session)
```

AST · строки 1600–1609

```
1602 Объявляет — using namespace NboSerializerLANSvc;
1603 Объявляет — using namespace NboSerializerEOSGSSvc;
1605 Вызывает SerializeFromBuffer(Packet, Session)
1606 Вызывает SerializeFromBuffer(Packet, Session.OwnerAccountId)
1607 Вызывает SerializeFromBuffer(Packet, Session.SessionInfo.SessionId)
1608 Вызывает SerializeFromBuffer(Packet, Session.SessionMembers)
```

<a id="sym-548052"></a>

## UE::Online::FSessionsEOSGS::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGS.cpp, строка 1611 · function

```
FAccountId UE::Online::FSessionsEOSGS::FindAccountId(const EOS_ProductUserId ProductUserId)
```

AST · строки 1611–1614

```
1613 Возвращает UE::Online::FindAccountId(Services.GetServicesProvider(), ProductUserId)
```

<a id="sym-548053"></a>

## UE::Online::ToServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 10 · function

```
EOS_EOnlineSessionPermissionLevel UE::Online::ToServiceType(const ESessionJoinPolicy & Value)
```

AST · строки 10–21

```
12 Выбор ветви — switch (Value)
14   Ветка ESessionJoinPolicy::Public
14     Возвращает EOS_EOnlineSessionPermissionLevel::EOS_OSPF_PublicAdvertised
15   Ветка ESessionJoinPolicy::FriendsOnly
15     Возвращает EOS_EOnlineSessionPermissionLevel::EOS_OSPF_JoinViaPresence
16   Ветка ESessionJoinPolicy::InviteOnly
16     Возвращает EOS_EOnlineSessionPermissionLevel::EOS_OSPF_InviteOnly
19 Вызывает checkNoEntry()
20 Возвращает EOS_EOnlineSessionPermissionLevel::EOS_OSPF_InviteOnly
```

<a id="sym-548054"></a>

## UE::Online::FromServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 23 · function

```
ESessionJoinPolicy UE::Online::FromServiceType(const EOS_EOnlineSessionPermissionLevel & Value)
```

AST · строки 23–34

```
25 Выбор ветви — switch (Value)
27   Ветка EOS_EOnlineSessionPermissionLevel::EOS_OSPF_PublicAdvertised
27     Возвращает ESessionJoinPolicy::Public
28   Ветка EOS_EOnlineSessionPermissionLevel::EOS_OSPF_JoinViaPresence
28     Возвращает ESessionJoinPolicy::FriendsOnly
29   Ветка EOS_EOnlineSessionPermissionLevel::EOS_OSPF_InviteOnly
29     Возвращает ESessionJoinPolicy::InviteOnly
32 Вызывает checkNoEntry()
33 Возвращает ESessionJoinPolicy::InviteOnly
```

<a id="sym-548055"></a>

## UE::Online::ToServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 36 · function

```
EOS_ESessionAttributeAdvertisementType UE::Online::ToServiceType(const ESchemaAttributeVisibility & Value)
```

AST · строки 36–46

```
38 Выбор ветви — switch (Value)
40   Ветка ESchemaAttributeVisibility::Private
40     Возвращает EOS_ESessionAttributeAdvertisementType::EOS_SAAT_DontAdvertise
41   Ветка ESchemaAttributeVisibility::Public
41     Возвращает EOS_ESessionAttributeAdvertisementType::EOS_SAAT_Advertise
44 Вызывает checkNoEntry()
45 Возвращает EOS_ESessionAttributeAdvertisementType::EOS_SAAT_DontAdvertise
```

<a id="sym-548056"></a>

## UE::Online::FromServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 48 · function

```
ESchemaAttributeVisibility UE::Online::FromServiceType(const EOS_ESessionAttributeAdvertisementType & Value)
```

AST · строки 48–58

```
50 Выбор ветви — switch (Value)
52   Ветка EOS_ESessionAttributeAdvertisementType::EOS_SAAT_DontAdvertise
52     Возвращает ESchemaAttributeVisibility::Private
53   Ветка EOS_ESessionAttributeAdvertisementType::EOS_SAAT_Advertise
53     Возвращает ESchemaAttributeVisibility::Public
56 Вызывает checkNoEntry()
57 Возвращает ESchemaAttributeVisibility::Private
```

<a id="sym-548057"></a>

## UE::Online::ToServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 60 · function

```
EOS_EOnlineComparisonOp UE::Online::ToServiceType(const ESchemaAttributeComparisonOp & Value)
```

AST · строки 60–77

```
62 Выбор ветви — switch (Value)
64   Ветка ESchemaAttributeComparisonOp::Equals
64     Возвращает EOS_EComparisonOp::EOS_CO_EQUAL
65   Ветка ESchemaAttributeComparisonOp::NotEquals
65     Возвращает EOS_EComparisonOp::EOS_CO_NOTEQUAL
66   Ветка ESchemaAttributeComparisonOp::GreaterThan
66     Возвращает EOS_EComparisonOp::EOS_CO_GREATERTHAN
67   Ветка ESchemaAttributeComparisonOp::GreaterThanEquals
67     Возвращает EOS_EComparisonOp::EOS_CO_GREATERTHANOREQUAL
68   Ветка ESchemaAttributeComparisonOp::LessThan
68     Возвращает EOS_EComparisonOp::EOS_CO_LESSTHAN
69   Ветка ESchemaAttributeComparisonOp::LessThanEquals
69     Возвращает EOS_EComparisonOp::EOS_CO_LESSTHANOREQUAL
70   Ветка ESchemaAttributeComparisonOp::Near
70     Возвращает EOS_EComparisonOp::EOS_CO_DISTANCE
71   Ветка ESchemaAttributeComparisonOp::In
71     Возвращает EOS_EComparisonOp::EOS_CO_ONEOF
72   Ветка ESchemaAttributeComparisonOp::NotIn
72     Возвращает EOS_EComparisonOp::EOS_CO_NOTANYOF
75 Вызывает checkNoEntry()
76 Возвращает EOS_EComparisonOp::EOS_CO_EQUAL
```

<a id="sym-548058"></a>

## UE::Online::FSessionAttributeConverter::ToService::FSessionAttributeConverter

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 79 · function

```
UE::Online::FSessionAttributeConverter::ToService::FSessionAttributeConverter(const FSchemaAttributeId & Key,const FSchemaVariant & Value)
```

AST · строки 79–83

```
80 Инициализирует — : FSessionAttributeConverter(TPair<FSchemaAttributeId, FSchemaVariant>(Key, Value))
81 Пустое тело функции.
```

<a id="sym-548059"></a>

## UE::Online::FSessionAttributeConverter::ToService::FSessionAttributeConverter

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 85 · function

```
UE::Online::FSessionAttributeConverter::ToService::FSessionAttributeConverter(const TPair<FSchemaAttributeId,FSchemaVariant> & InData)
```

AST · строки 85–113

```
86 Инициализирует — : KeyConverterStorage(*InData.Key.ToString())
88 Записывает в AttributeData.ApiVersion значение 1
89 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_ATTRIBUTEDATA_API_LATEST, 1)
91 Записывает в AttributeData.Key значение KeyConverterStorage.Get()
93 Выбор ветви — switch (InData.Value.VariantType)
95   Ветка ESchemaAttributeType::Bool
96     Записывает в AttributeData.ValueType значение EOS_ESessionAttributeType::EOS_AT_BOOLEAN
97     Записывает в AttributeData.Value.AsBool значение InData.Value.GetBoolean()
98     Выходит из ближайшего цикла или switch — break;
99   Ветка ESchemaAttributeType::Double
100     Записывает в AttributeData.ValueType значение EOS_ESessionAttributeType::EOS_AT_DOUBLE
101     Записывает в AttributeData.Value.AsDouble значение InData.Value.GetDouble()
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ESchemaAttributeType::Int64
104     Записывает в AttributeData.ValueType значение EOS_ESessionAttributeType::EOS_AT_INT64
105     Записывает в AttributeData.Value.AsInt64 значение InData.Value.GetInt64()
106     Выходит из ближайшего цикла или switch — break;
107   Ветка ESchemaAttributeType::String
108     Записывает в AttributeData.ValueType значение EOS_ESessionAttributeType::EOS_AT_STRING
109     Вызывает ValueConverterStorage.Emplace(*InData.Value.GetString())
110     Записывает в AttributeData.Value.AsUtf8 значение ValueConverterStorage->Get()
111     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-548060"></a>

## UE::Online::FSessionAttributeConverter::FromService::FSessionAttributeConverter

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SessionsEOSGSTypes.cpp, строка 115 · function

```
UE::Online::FSessionAttributeConverter::FromService::FSessionAttributeConverter(const EOS_Sessions_AttributeData & InData)
```

AST · строки 115–140

```
117 Объявляет — FSchemaAttributeId AttributeId = FSchemaAttributeId(UTF8_TO_TCHAR(InData.Key));
118 Объявляет — FSchemaVariant VariantData;
120 Выбор ветви — switch (InData.ValueType)
122   Ветка EOS_ESessionAttributeType::EOS_AT_BOOLEAN
123     Вызывает VariantData.Set(InData.Value.AsBool != 0)
124     Выходит из ближайшего цикла или switch — break;
125   Ветка EOS_ESessionAttributeType::EOS_AT_INT64
126     Вызывает VariantData.Set(static_cast<int64>(InData.Value.AsInt64))
127     Выходит из ближайшего цикла или switch — break;
128   Ветка EOS_ESessionAttributeType::EOS_AT_DOUBLE
129     Вызывает VariantData.Set(InData.Value.AsDouble)
130     Выходит из ближайшего цикла или switch — break;
131   Ветка EOS_ESessionAttributeType::EOS_AT_STRING
132     Вызывает VariantData.Set(UTF8_TO_TCHAR(InData.Value.AsUtf8))
133     Выходит из ближайшего цикла или switch — break;
134   Ветка default
135     Вызывает checkNoEntry()
136     Выходит из ближайшего цикла или switch — break;
139 Записывает в AttributeData значение TPair<FSchemaAttributeId, FSchemaVariant>(MoveTemp(AttributeId), MoveTemp(VariantData))
```

<a id="sym-548061"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::FSocketSubsystemEOSUtils_OnlineServicesEOS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.cpp, строка 16 · function

```
UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::FSocketSubsystemEOSUtils_OnlineServicesEOS(FOnlineServicesEOSGS & InServicesEOSGS)
```

AST · строки 16–19

```
17 Инициализирует — : ServicesEOSGS(InServicesEOSGS)
18 Пустое тело функции.
```

<a id="sym-548062"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::~FSocketSubsystemEOSUtils_OnlineServicesEOS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.cpp, строка 21 · function

```
UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::~FSocketSubsystemEOSUtils_OnlineServicesEOS()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-548063"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetLocalUserId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.cpp, строка 26 · function

```
EOS_ProductUserId UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetLocalUserId()
```

AST · строки 26–48

```
28 Объявляет — EOS_ProductUserId Result = nullptr;
30 Объявляет — IAuthPtr AuthEOS = ServicesEOSGS.GetAuthInterface();
31 Вызывает check(AuthEOS)
33 Объявляет — FAuthGetLocalOnlineUserByPlatformUserId::Params AuthParams;
34 Записывает в AuthParams.PlatformUserId значение FPlatformMisc::GetPlatformUserForUserIndex(0)
35 Объявляет — TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> AuthResult = AuthEOS->GetLocalOnlineUserByPlatformUserId(MoveTemp(AuthParams));
36 Если (AuthResult.IsOk())
38   Объявляет — UE::Online::FAuthGetLocalOnlineUserByPlatformUserId::Result OkValue = AuthResult.GetOkValue();
40   Записывает в Result значение GetProductUserIdChecked(OkValue.AccountInfo->AccountId)
42 Иначе
44   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSocketSubsystemEOSUtils_OnlineServicesEOS::GetLocalUserId] Unable to get account for platform user id [%ls]. Error=[%ls]", *ToLogString(AuthParams.PlatformUserId), *AuthResult.GetErrorValue().GetLogString(true))
47 Возвращает Result
```

<a id="sym-548064"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::IsLoggedIn

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.cpp, строка 51 · function

```
bool UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::IsLoggedIn()
```

AST · строки 51–57

```
53 Объявляет — IAuthPtr Auth = ServicesEOSGS.GetAuthInterface();
54 Вызывает check(Auth)
56 Возвращает Auth->IsLoggedIn(FPlatformMisc::GetPlatformUserForUserIndex(0))
```

<a id="sym-548065"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSessionId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.cpp, строка 59 · function

```
FString UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSessionId()
```

AST · строки 59–101

```
61 Объявляет — FString Result;
63 Объявляет — IAuthPtr AuthEOS = ServicesEOSGS.GetAuthInterface();
64 Вызывает check(AuthEOS)
66 Объявляет — FAuthGetLocalOnlineUserByPlatformUserId::Params AuthParams;
67 Записывает в AuthParams.PlatformUserId значение FPlatformMisc::GetPlatformUserForUserIndex(0)
68 Объявляет — TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> AuthResult = AuthEOS->GetLocalOnlineUserByPlatformUserId(MoveTemp(AuthParams));
69 Если (AuthResult.IsOk())
71   Объявляет — FAuthGetLocalOnlineUserByPlatformUserId::Result* AuthOkValue = AuthResult.TryGetOkValue();
73   Объявляет — ILobbiesPtr LobbiesEOS = ServicesEOSGS.GetLobbiesInterface();
74   Вызывает check(LobbiesEOS)
76   Объявляет — FGetJoinedLobbies::Params LobbiesParams;
77   Записывает в LobbiesParams.LocalAccountId значение AuthOkValue->AccountInfo->AccountId
78   Объявляет — TOnlineResult<FGetJoinedLobbies> LobbiesResult = LobbiesEOS->GetJoinedLobbies(MoveTemp(LobbiesParams));
79   Если (LobbiesResult.IsOk())
81     Объявляет — FGetJoinedLobbies::Result* LobbiesOkValue = LobbiesResult.TryGetOkValue();
90   Иначе
92     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSessionId] Unable to get joined lobbies for local user id [%ls]. Error=[%ls]", *ToLogString(LobbiesParams.LocalAccountId), *AuthResult.GetErrorValue().GetLogString(true))
95 Иначе
97   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSessionId] Unable to get account for platform user id [%ls]. Error=[%ls]", *ToLogString(AuthParams.PlatformUserId), *AuthResult.GetErrorValue().GetLogString(true))
100 Возвращает Result
```

<a id="sym-548066"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSubsystemInstanceName

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.cpp, строка 103 · function

```
FName UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSubsystemInstanceName()
```

Возвращает результат ServicesEOSGS.GetInstanceName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ServicesEOSGS.GetInstanceName()
```

<a id="sym-548067"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::FSocketSubsystemEOSUtils_OnlineServicesEOS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.h, строка 16 · prototype

```
UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::FSocketSubsystemEOSUtils_OnlineServicesEOS(FOnlineServicesEOSGS & InServicesEOS)
```

[Разбор связанной реализации](symbols-0549.md#sym-548061)

<a id="sym-548068"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::~FSocketSubsystemEOSUtils_OnlineServicesEOS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.h, строка 17 · prototype

```
UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::~FSocketSubsystemEOSUtils_OnlineServicesEOS()
```

[Разбор связанной реализации](symbols-0549.md#sym-548062)

<a id="sym-548069"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetLocalUserId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.h, строка 20 · prototype

```
EOS_ProductUserId UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetLocalUserId()
```

[Разбор связанной реализации](symbols-0549.md#sym-548063)

<a id="sym-548070"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSessionId

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.h, строка 22 · prototype

```
FString UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSessionId()
```

[Разбор связанной реализации](symbols-0549.md#sym-548065)

<a id="sym-548071"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSubsystemInstanceName

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.h, строка 23 · prototype

```
FName UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::GetSubsystemInstanceName()
```

[Разбор связанной реализации](symbols-0549.md#sym-548066)

<a id="sym-548072"></a>

## UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::IsLoggedIn

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/SocketSubsystemEOSUtils_OnlineServicesEOSGS.h, строка 24 · prototype

```
bool UE::Online::FSocketSubsystemEOSUtils_OnlineServicesEOS::IsLoggedIn()
```

[Разбор связанной реализации](symbols-0549.md#sym-548064)

<a id="sym-548073"></a>

## UE::Online::FStatsEOSGS::FStatsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 24 · function

```
UE::Online::FStatsEOSGS::FStatsEOSGS(FOnlineServicesEpicCommon & InServices)
```

AST · строки 24–27

```
25 Инициализирует — : Super(InServices)
26 Пустое тело функции.
```

<a id="sym-548074"></a>

## UE::Online::FStatsEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 29 · function

```
void UE::Online::FStatsEOSGS::Initialize()
```

AST · строки 29–35

```
31 Вызывает Super::Initialize()
33 Записывает в StatsHandle значение EOS_Platform_GetStatsInterface(*GetServices<FOnlineServicesEpicCommon>().GetEOSPlatformHandle())
34 Вызывает check(StatsHandle)
```

<a id="sym-548075"></a>

## UE::Online::FStatsEOSGS::UpdateStats

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 37 · function

```
TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsEOSGS::UpdateStats(FUpdateStats::Params && Params)
```

AST · строки 37–142

```
39 Объявляет — TOnlineAsyncOpRef<FUpdateStats> Op = GetOp<FUpdateStats>(MoveTemp(Params));
41 Если (!Services.Get<IAuth>()->IsLoggedIn(Op->GetParams().LocalAccountId))
43   Вызывает Op->SetError(Errors::InvalidUser())
44   Возвращает Op->GetHandle()
47 Перебор — for (const FUserStats& UpdateUserStats : Op->GetParams().UpdateUsersStats)
49   Если (Op->GetParams().LocalAccountId != UpdateUserStats.AccountId)
52     Вызывает Op->SetError(Errors::InvalidParams())
53     Возвращает Op->GetHandle()
57 Перебор — for (const FUserStats& UpdateUserStats : Op->GetParams().UpdateUsersStats)
59   Вызывает Op->Then([this, &UpdateUserStats](TOnlineAsyncOp<FUpdateStats>& InAsyncOp, TPromise<const EOS_Stats_IngestStatCompleteCallbackInfo*>&& Promise) { TArray<EOS_Stats_IngestData> EOSData; TArray<FStatNameRawBufferEOS> EOSStatNames; // Preallocate all of the memory EOSData.AddZeroed(UpdateUserStats.Stats.Num()); EOSStatNames.AddZeroed(UpdateUserStats.Stats.Num()); uint32 Index = 0; for (const TPair<FString, FStatValue>& StatPair : UpdateUserStats.Stats) { EOS_Stats_IngestData& EOSStat = EOSData[Index]; EOSStat.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_STATS_INGESTDATA_API_LATEST, 1); const FStatDefinition* StatDefinition = GetStatDefinition(StatPair.Key); check(StatDefinition); check(StatPair.Value.GetType() == StatDefinition->DefaultValue.GetType()); switch (StatPair.Value.GetType()) { case ESchemaAttributeType::Bool: EOSStat.IngestAmount = StatPair.Value.GetBoolean(); break; case ESchemaAttributeType::Double: { double ConvertedDouble = StatPair.Value.GetDouble() / UE_ONLINE_STAT_EOS_DOUBLE_PRECISION; double MinLimit = static_cast<double>(TNumericLimits<int32>::Min()); double MaxLimit = static_cast<double>(TNumericLimits<int32>::Max()); check(ConvertedDouble > MinLimit && ConvertedDouble < MaxLimit); EOSStat.IngestAmount = static_cast<int32>(FMath::Clamp(ConvertedDouble, MinLimit, MaxLimit)); break; } case ESchemaAttributeType::Int64: { int64 MinLimit = static_cast<int64>(TNumericLimits<int32>::Min()); int64 MaxLimit = static_cast<int64>(TNumericLimits<int32>::Max()); check(StatPair.Value.GetInt64() > MinLimit && StatPair.Value.GetInt64() < MaxLimit); EOSStat.IngestAmount = static_cast<int32>(FMath::Clamp(StatPair.Value.GetInt64(), MinLimit, MaxLimit)); break; } default: checkNoEntry(); // Intentional fallthrough case ESchemaAttributeType::String: // Not supported break; } FCStringAnsi::Strncpy(EOSStatNames[Index].StatName, TCHAR_TO_UTF8(*StatPair.Key), UE_ONLINE_STAT_EOS_NAME_MAX_LENGTH); EOSStat.StatName = EOSStatNames[Index].StatName; Index++; } EOS_Stats_IngestStatOptions Options = { }; Options.ApiVersion = 3; UE_EOS_CHECK_API_MISMATCH(EOS_STATS_INGESTSTAT_API_LATEST, 3); Options.LocalUserId = GetProductUserIdChecked(InAsyncOp.GetParams().LocalAccountId); Options.TargetUserId = GetProductUserIdChecked(UpdateUserStats.AccountId); Options.Stats = EOSData.GetData(); Options.StatsCount = EOSData.Num(); EOS_Async(EOS_Stats_IngestStat, StatsHandle, Options, MoveTemp(Promise)); }) .Then([this](TOnlineAsyncOp<FUpdateStats>& InAsyncOp, const EOS_Stats_IngestStatCompleteCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Stats_IngestStat failed with result=[%ls]", *LexToString(Data->ResultCode)); InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode)); return; } })
133 Вызывает Op->Then([this](TOnlineAsyncOp<FUpdateStats>& InAsyncOp) { InAsyncOp.SetResult({}); OnStatsUpdatedEvent.Broadcast(InAsyncOp.GetParams()); })
139 Вызывает Op->Enqueue(GetSerialQueue())
141 Возвращает Op->GetHandle()
```

<a id="sym-548076"></a>

## UE::Online::FStatsEOSGS::UpdateStats::__anond69efc420102

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 60 · function

```
UE::Online::FStatsEOSGS::UpdateStats::__anond69efc420102(TOnlineAsyncOp<FUpdateStats>& InAsyncOp, TPromise<const EOS_Stats_IngestStatCompleteCallbackInfo*>&& Promise)
```

Лямбда AST · строки 60–121

```
59 Захват лямбды — [this, &UpdateUserStats]
61 Объявляет — TArray<EOS_Stats_IngestData> EOSData;
62 Объявляет — TArray<FStatNameRawBufferEOS> EOSStatNames;
65 Вызывает EOSData.AddZeroed(UpdateUserStats.Stats.Num())
66 Вызывает EOSStatNames.AddZeroed(UpdateUserStats.Stats.Num())
68 Объявляет — uint32 Index = 0;
69 Перебор — for (const TPair<FString, FStatValue>& StatPair : UpdateUserStats.Stats)
71   Объявляет — EOS_Stats_IngestData& EOSStat = EOSData[Index];
72   Записывает в EOSStat.ApiVersion значение 1
73   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_INGESTDATA_API_LATEST, 1)
75   Объявляет — const FStatDefinition* StatDefinition = GetStatDefinition(StatPair.Key);
76   Вызывает check(StatDefinition)
77   Вызывает check(StatPair.Value.GetType() == StatDefinition->DefaultValue.GetType())
79   Выбор ветви — switch (StatPair.Value.GetType())
81     Ветка ESchemaAttributeType::Bool
82       Записывает в EOSStat.IngestAmount значение StatPair.Value.GetBoolean()
83       Выходит из ближайшего цикла или switch — break;
84     Ветка ESchemaAttributeType::Double
86       Объявляет — double ConvertedDouble = StatPair.Value.GetDouble() / UE_ONLINE_STAT_EOS_DOUBLE_PRECISION;
87       Объявляет — double MinLimit = static_cast<double>(TNumericLimits<int32>::Min());
88       Объявляет — double MaxLimit = static_cast<double>(TNumericLimits<int32>::Max());
89       Вызывает check(ConvertedDouble > MinLimit && ConvertedDouble < MaxLimit)
90       Записывает в EOSStat.IngestAmount значение static_cast<int32>(FMath::Clamp(ConvertedDouble, MinLimit, MaxLimit))
91       Выходит из ближайшего цикла или switch — break;
93     Ветка ESchemaAttributeType::Int64
95       Объявляет — int64 MinLimit = static_cast<int64>(TNumericLimits<int32>::Min());
96       Объявляет — int64 MaxLimit = static_cast<int64>(TNumericLimits<int32>::Max());
97       Вызывает check(StatPair.Value.GetInt64() > MinLimit && StatPair.Value.GetInt64() < MaxLimit)
98       Записывает в EOSStat.IngestAmount значение static_cast<int32>(FMath::Clamp(StatPair.Value.GetInt64(), MinLimit, MaxLimit))
99       Выходит из ближайшего цикла или switch — break;
101     Ветка default
101       Вызывает checkNoEntry()
102     Ветка ESchemaAttributeType::String
103       Выходит из ближайшего цикла или switch — break;
106   Вызывает FCStringAnsi::Strncpy(EOSStatNames[Index].StatName, TCHAR_TO_UTF8(*StatPair.Key), UE_ONLINE_STAT_EOS_NAME_MAX_LENGTH)
107   Записывает в EOSStat.StatName значение EOSStatNames[Index].StatName
109   Операция — Index++
112 Объявляет — EOS_Stats_IngestStatOptions Options = { };
113 Записывает в Options.ApiVersion значение 3
114 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_INGESTSTAT_API_LATEST, 3)
115 Записывает в Options.LocalUserId значение GetProductUserIdChecked(InAsyncOp.GetParams().LocalAccountId)
116 Записывает в Options.TargetUserId значение GetProductUserIdChecked(UpdateUserStats.AccountId)
117 Записывает в Options.Stats значение EOSData.GetData()
118 Записывает в Options.StatsCount значение EOSData.Num()
120 Вызывает EOS_Async(EOS_Stats_IngestStat, StatsHandle, Options, MoveTemp(Promise))
```

<a id="sym-548077"></a>

## UE::Online::FStatsEOSGS::UpdateStats::__anond69efc420202

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 123 · function

```
UE::Online::FStatsEOSGS::UpdateStats::__anond69efc420202(TOnlineAsyncOp<FUpdateStats>& InAsyncOp, const EOS_Stats_IngestStatCompleteCallbackInfo* Data)
```

Лямбда AST · строки 123–130

```
122 Захват лямбды — [this]
124 Если (Data->ResultCode != EOS_EResult::EOS_Success)
126   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Stats_IngestStat failed with result=[%ls]", *LexToString(Data->ResultCode))
127   Вызывает InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode))
128   Завершает вызов без значения
```

<a id="sym-548078"></a>

## UE::Online::FStatsEOSGS::UpdateStats::__anond69efc420302

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 134 · function

```
UE::Online::FStatsEOSGS::UpdateStats::__anond69efc420302(TOnlineAsyncOp<FUpdateStats>& InAsyncOp)
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — [this]
135 Вызывает InAsyncOp.SetResult({})
136 Вызывает OnStatsUpdatedEvent.Broadcast(InAsyncOp.GetParams())
```

<a id="sym-548079"></a>

## UE::Online::Private::QueryStatsEOS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 147 · function

```
void UE::Online::Private::QueryStatsEOS(EOnlineServices Services,EOS_HStats StatsHandle,const FAccountId & LocalAccountId,const FAccountId & TargetAccountId,const TArray<FString> & StatNames,TPromise<const EOS_Stats_OnQueryStatsCompleteCallbackInfo * > && Promise)
```

AST · строки 147–175

```
149 Объявляет — EOS_Stats_QueryStatsOptions Options;
150 Записывает в Options.ApiVersion значение 3
151 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_INGESTSTAT_API_LATEST, 3)
152 Записывает в Options.StartTime значение EOS_STATS_TIME_UNDEFINED
153 Записывает в Options.EndTime значение EOS_STATS_TIME_UNDEFINED
155 Объявляет — TArray<FStatNameRawBufferEOS> EOSStatNames;
156 Объявляет — TArray<char*> EOSStatNamesPtr;
158 Вызывает EOSStatNames.AddZeroed(StatNames.Num())
159 Вызывает EOSStatNamesPtr.AddZeroed(StatNames.Num())
161 Объявляет — uint32 Index = 0;
162 Перебор — for (const FString& StatName : StatNames)
164   Вызывает FCStringAnsi::Strncpy(EOSStatNames[Index].StatName, TCHAR_TO_UTF8(*StatName), UE_ONLINE_STAT_EOS_NAME_MAX_LENGTH)
165   Записывает в EOSStatNamesPtr[Index] значение EOSStatNames[Index].StatName
166   Операция — Index++
169 Записывает в Options.StatNames значение (const char**)EOSStatNamesPtr.GetData()
170 Записывает в Options.StatNamesCount значение StatNames.Num()
171 Записывает в Options.LocalUserId значение GetProductUserIdChecked(LocalAccountId)
172 Записывает в Options.TargetUserId значение GetProductUserIdChecked(TargetAccountId)
174 Вызывает EOS_Async(EOS_Stats_QueryStats, StatsHandle, Options, MoveTemp(Promise))
```

<a id="sym-548080"></a>

## UE::Online::FStatsEOSGS::ReadStatsFromEOSResult

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 179 · function

```
void UE::Online::FStatsEOSGS::ReadStatsFromEOSResult(const EOS_Stats_OnQueryStatsCompleteCallbackInfo * Data,const TArray<FString> & StatNames,TMap<FString,FStatValue> & OutStats)
```

AST · строки 179–224

```
181 Перебор — for (const FString& StatName : StatNames)
183   Объявляет — char StatNameANSI[UE_ONLINE_STAT_EOS_NAME_MAX_LENGTH];
184   Объявляет — EOS_Stats_CopyStatByNameOptions Options = { };
185   Записывает в Options.ApiVersion значение 1
186   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_COPYSTATBYNAME_API_LATEST, 1)
187   Записывает в Options.TargetUserId значение Data->TargetUserId
188   Записывает в Options.Name значение StatNameANSI
189   Вызывает FCStringAnsi::Strncpy(StatNameANSI, TCHAR_TO_UTF8(*StatName), UE_ONLINE_STAT_EOS_NAME_MAX_LENGTH)
191   Объявляет — EOS_Stats_Stat* ReadStat = nullptr;
193   Объявляет — const FStatDefinition* StatDefinition = GetStatDefinition(StatName);
194   Вызывает check(StatDefinition)
196   Объявляет — FStatValue StatValue = StatDefinition->DefaultValue;
197   Если (EOS_Stats_CopyStatByName(StatsHandle, &Options, &ReadStat) == EOS_EResult::EOS_Success)
199     Выбор ветви — switch (StatDefinition->DefaultValue.GetType())
201       Ветка ESchemaAttributeType::Bool
202         Вызывает StatValue.Set(static_cast<bool>(ReadStat->Value != 0))
203         Выходит из ближайшего цикла или switch — break;
204       Ветка ESchemaAttributeType::Double
205         Вызывает StatValue.Set(static_cast<double>(ReadStat->Value) * UE_ONLINE_STAT_EOS_DOUBLE_PRECISION)
206         Выходит из ближайшего цикла или switch — break;
207       Ветка ESchemaAttributeType::Int64
208         Вызывает StatValue.Set(static_cast<int64>(ReadStat->Value))
209         Выходит из ближайшего цикла или switch — break;
210       Ветка default
210         Вызывает checkNoEntry()
211       Ветка ESchemaAttributeType::String
212         Выходит из ближайшего цикла или switch — break;
214     Вызывает OutStats.Add(StatName, FStatValue(static_cast<int64>(ReadStat->Value)))
215     Вызывает EOS_Stats_Stat_Release(ReadStat)
217   Иначе
220     Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "Value not found for stat %ls, adding empty value", *StatName)
222   Вызывает OutStats.Add(StatName, MoveTemp(StatValue))
```

<a id="sym-548081"></a>

## UE::Online::FStatsEOSGS::QueryStats

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 226 · function

```
TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsEOSGS::QueryStats(FQueryStats::Params && Params)
```

AST · строки 226–268

```
228 Объявляет — TOnlineAsyncOpRef<FQueryStats> Op = GetJoinableOp<FQueryStats>(MoveTemp(Params));
229 Если (!Op->IsReady())
231   Вызывает Op->Then([this](TOnlineAsyncOp<FQueryStats>& InAsyncOp) { const FQueryStats::Params& Params = InAsyncOp.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { InAsyncOp.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FQueryStats>& InAsyncOp, TPromise<const EOS_Stats_OnQueryStatsCompleteCallbackInfo*>&& Promise) { const FQueryStats::Params& Params = InAsyncOp.GetParams(); Private::QueryStatsEOS(Services.GetServicesProvider(), StatsHandle, Params.LocalAccountId, Params.TargetAccountId, Params.StatNames, MoveTemp(Promise)); }) .Then([this](TOnlineAsyncOp<FQueryStats>& InAsyncOp, const EOS_Stats_OnQueryStatsCompleteCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Stats_QueryStats failed with result=[%ls]", *LexToString(Data->ResultCode)); InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode)); return; } const FQueryStats::Params& Params = InAsyncOp.GetParams(); FQueryStats::Result Result; ReadStatsFromEOSResult(Data, Params.StatNames, Result.Stats); FUserStats UserStats; UserStats.AccountId = Params.TargetAccountId; UserStats.Stats = Result.Stats; CacheUserStats(UserStats); InAsyncOp.SetResult(MoveTemp(Result)); }) .Enqueue(GetSerialQueue())
267 Возвращает Op->GetHandle()
```

<a id="sym-548082"></a>

## UE::Online::FStatsEOSGS::QueryStats::__anond69efc420402

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 232 · function

```
UE::Online::FStatsEOSGS::QueryStats::__anond69efc420402(TOnlineAsyncOp<FQueryStats>& InAsyncOp)
```

Лямбда AST · строки 232–238

```
231 Захват лямбды — [this]
233 Объявляет — const FQueryStats::Params& Params = InAsyncOp.GetParams();
234 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
236   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
```

<a id="sym-548083"></a>

## UE::Online::FStatsEOSGS::QueryStats::__anond69efc420502

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 240 · function

```
UE::Online::FStatsEOSGS::QueryStats::__anond69efc420502(TOnlineAsyncOp<FQueryStats>& InAsyncOp, TPromise<const EOS_Stats_OnQueryStatsCompleteCallbackInfo*>&& Promise)
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — [this]
241 Объявляет — const FQueryStats::Params& Params = InAsyncOp.GetParams();
242 Вызывает Private::QueryStatsEOS(Services.GetServicesProvider(), StatsHandle, Params.LocalAccountId, Params.TargetAccountId, Params.StatNames, MoveTemp(Promise))
```

<a id="sym-548084"></a>

## UE::Online::FStatsEOSGS::QueryStats::__anond69efc420602

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 245 · function

```
UE::Online::FStatsEOSGS::QueryStats::__anond69efc420602(TOnlineAsyncOp<FQueryStats>& InAsyncOp, const EOS_Stats_OnQueryStatsCompleteCallbackInfo* Data)
```

Лямбда AST · строки 245–264

```
244 Захват лямбды — [this]
246 Если (Data->ResultCode != EOS_EResult::EOS_Success)
248   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Stats_QueryStats failed with result=[%ls]", *LexToString(Data->ResultCode))
249   Вызывает InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode))
250   Завершает вызов без значения
253 Объявляет — const FQueryStats::Params& Params = InAsyncOp.GetParams();
255 Объявляет — FQueryStats::Result Result;
256 Вызывает ReadStatsFromEOSResult(Data, Params.StatNames, Result.Stats)
258 Объявляет — FUserStats UserStats;
259 Записывает в UserStats.AccountId значение Params.TargetAccountId
260 Записывает в UserStats.Stats значение Result.Stats
261 Вызывает CacheUserStats(UserStats)
263 Вызывает InAsyncOp.SetResult(MoveTemp(Result))
```

<a id="sym-548085"></a>

## UE::Online::FStatsEOSGS::BatchQueryStats

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 270 · function

```
TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsEOSGS::BatchQueryStats(FBatchQueryStats::Params && Params)
```

AST · строки 270–321

```
272 Объявляет — TOnlineAsyncOpRef<FBatchQueryStats> Op = GetJoinableOp<FBatchQueryStats>(MoveTemp(Params));
273 Если (!Op->IsReady())
275   Вызывает Op->Then([this](TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp) { const FBatchQueryStats::Params& Params = InAsyncOp.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { InAsyncOp.SetError(Errors::InvalidUser()); } else if (Params.TargetAccountIds.IsEmpty() || Params.StatNames.IsEmpty()) { InAsyncOp.SetError(Errors::InvalidParams()); } })
288   Перебор — for (const FAccountId& TargetAccountId : Op->GetParams().TargetAccountIds)
290     Вызывает Op->Then([this, TargetAccountId](TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp, TPromise<const EOS_Stats_OnQueryStatsCompleteCallbackInfo*>&& Promise) { Private::QueryStatsEOS(Services.GetServicesProvider(), StatsHandle, InAsyncOp.GetParams().LocalAccountId, TargetAccountId, InAsyncOp.GetParams().StatNames, MoveTemp(Promise)); }) .Then([this, TargetAccountId](TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp, const EOS_Stats_OnQueryStatsCompleteCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_Stats_QueryStats failed with result=[%ls]", *LexToString(Data->ResultCode)); BatchQueriedUsersStats.Reset(); InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode)); return; } FUserStats& UserStats = BatchQueriedUsersStats.Emplace_GetRef(); UserStats.AccountId = TargetAccountId; ReadStatsFromEOSResult(Data, InAsyncOp.GetParams().StatNames, UserStats.Stats); CacheUserStats(UserStats); })
312   Вызывает Op->Then([this](TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp) { FBatchQueryStats::Result Result; Result.UsersStats = MoveTemp(BatchQueriedUsersStats); InAsyncOp.SetResult(MoveTemp(Result)); }) .Enqueue(GetSerialQueue())
320 Возвращает Op->GetHandle()
```

<a id="sym-548086"></a>

## UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420702

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 276 · function

```
UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420702(TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp)
```

Лямбда AST · строки 276–286

```
275 Захват лямбды — [this]
277 Объявляет — const FBatchQueryStats::Params& Params = InAsyncOp.GetParams();
278 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
280   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
282 Иначе
282   Если (Params.TargetAccountIds.IsEmpty() || Params.StatNames.IsEmpty())
284     Вызывает InAsyncOp.SetError(Errors::InvalidParams())
```

<a id="sym-548087"></a>

## UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420802

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 291 · function

```
UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420802(TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp, TPromise<const EOS_Stats_OnQueryStatsCompleteCallbackInfo*>&& Promise)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this, TargetAccountId]
292 Вызывает Private::QueryStatsEOS(Services.GetServicesProvider(), StatsHandle, InAsyncOp.GetParams().LocalAccountId, TargetAccountId, InAsyncOp.GetParams().StatNames, MoveTemp(Promise))
```

<a id="sym-548088"></a>

## UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420902

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 295 · function

```
UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420902(TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp, const EOS_Stats_OnQueryStatsCompleteCallbackInfo* Data)
```

Лямбда AST · строки 295–309

```
294 Захват лямбды — [this, TargetAccountId]
296 Если (Data->ResultCode != EOS_EResult::EOS_Success)
298   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_Stats_QueryStats failed with result=[%ls]", *LexToString(Data->ResultCode))
299   Вызывает BatchQueriedUsersStats.Reset()
300   Вызывает InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode))
301   Завершает вызов без значения
304 Объявляет — FUserStats& UserStats = BatchQueriedUsersStats.Emplace_GetRef();
305 Записывает в UserStats.AccountId значение TargetAccountId
307 Вызывает ReadStatsFromEOSResult(Data, InAsyncOp.GetParams().StatNames, UserStats.Stats)
308 Вызывает CacheUserStats(UserStats)
```

<a id="sym-548089"></a>

## UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420a02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/StatsEOSGS.cpp, строка 313 · function

```
UE::Online::FStatsEOSGS::BatchQueryStats::__anond69efc420a02(TOnlineAsyncOp<FBatchQueryStats>& InAsyncOp)
```

Лямбда AST · строки 313–317

```
312 Захват лямбды — [this]
314 Объявляет — FBatchQueryStats::Result Result;
315 Записывает в Result.UsersStats значение MoveTemp(BatchQueriedUsersStats)
316 Вызывает InAsyncOp.SetResult(MoveTemp(Result))
```

<a id="sym-548090"></a>

## UE::Online::FTitleFileEOSGS::FTitleFileEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 17 · function

```
UE::Online::FTitleFileEOSGS::FTitleFileEOSGS(FOnlineServicesEpicCommon & InServices)
```

AST · строки 17–20

```
18 Инициализирует — : Super(InServices)
19 Пустое тело функции.
```

<a id="sym-548091"></a>

## UE::Online::FTitleFileEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 22 · function

```
void UE::Online::FTitleFileEOSGS::Initialize()
```

AST · строки 22–28

```
24 Вызывает Super::Initialize()
26 Записывает в TitleStorageHandle значение EOS_Platform_GetTitleStorageInterface(*GetServices<FOnlineServicesEpicCommon>().GetEOSPlatformHandle())
27 Вызывает check(TitleStorageHandle)
```

<a id="sym-548092"></a>

## UE::Online::FTitleFileEOSGS::UpdateConfig

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 30 · function

```
void UE::Online::FTitleFileEOSGS::UpdateConfig()
```

AST · строки 30–34

```
32 Вызывает Super::UpdateConfig()
33 Вызывает LoadConfig(Config)
```

<a id="sym-548093"></a>

## UE::Online::FTitleFileEOSGS::EnumerateFiles

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 36 · function

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileEOSGS::EnumerateFiles(FTitleFileEnumerateFiles::Params && InParams)
```

AST · строки 36–121

```
38 Объявляет — TOnlineAsyncOpRef<FTitleFileEnumerateFiles> Op = GetJoinableOp<FTitleFileEnumerateFiles>(MoveTemp(InParams));
39 Если (!Op->IsReady())
41   Вызывает Op->Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp) { const FTitleFileEnumerateFiles::Params& Params = InAsyncOp.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { InAsyncOp.SetError(Errors::InvalidUser()); } else if (Config.SearchTag.IsEmpty()) { InAsyncOp.SetError(Errors::NotConfigured()); } }) .Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp, TPromise<const EOS_TitleStorage_QueryFileListCallbackInfo*>&& Promise) { const FTitleFileEnumerateFiles::Params& Params = InAsyncOp.GetParams(); const FTCHARToUTF8 Utf8SearchTag(*Config.SearchTag); const char* SearchTagPtr = Utf8SearchTag.Get(); EOS_TitleStorage_QueryFileListOptions Options = {}; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_QUERYFILELISTOPTIONS_API_LATEST, 1); Options.LocalUserId = GetProductUserIdChecked(Params.LocalAccountId); Options.ListOfTagsCount = 1; Options.ListOfTags = &SearchTagPtr; EOS_Async(EOS_TitleStorage_QueryFileList, TitleStorageHandle, Options, MoveTemp(Promise)); }) .Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp, const EOS_TitleStorage_QueryFileListCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_TitleStorage_QueryFileList failed with result=[%ls]", *LexToString(Data->ResultCode)); InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode)); return; } const FTitleFileEnumerateFiles::Params& Params = InAsyncOp.GetParams(); const EOS_ProductUserId LocalUserPuid = GetProductUserIdChecked(Params.LocalAccountId); EOS_TitleStorage_GetFileMetadataCountOptions GetCountOptions; GetCountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_GETFILEMETADATACOUNTOPTIONS_API_LATEST, 1); GetCountOptions.LocalUserId = LocalUserPuid; const uint32_t NumFiles = EOS_TitleStorage_GetFileMetadataCount(TitleStorageHandle, &GetCountOptions); TArray<FString> NewEnumeratedFiles; NewEnumeratedFiles.Reserve(NumFiles); for (uint32_t FileIdx = 0; FileIdx < NumFiles; FileIdx++) { EOS_TitleStorage_CopyFileMetadataAtIndexOptions CopyOptions; CopyOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1); CopyOptions.LocalUserId = LocalUserPuid; CopyOptions.Index = FileIdx; EOS_TitleStorage_FileMetadata* FileMetadata = nullptr; const EOS_EResult Result = EOS_TitleStorage_CopyFileMetadataAtIndex(TitleStorageHandle, &CopyOptions, &FileMetadata); if (Result != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_TitleStorage_CopyFileMetadataAtIndex failed with result=[%ls]", *LexToString(Result)); InAsyncOp.SetError(Errors::FromEOSResult(Result)); return; } NewEnumeratedFiles.Emplace(UTF8_TO_TCHAR(FileMetadata->Filename)); EOS_TitleStorage_FileMetadata_Release(FileMetadata); } EnumeratedFiles.Emplace(MoveTemp(NewEnumeratedFiles)); InAsyncOp.SetResult({}); }) .Enqueue(GetSerialQueue())
120 Возвращает Op->GetHandle()
```

<a id="sym-548094"></a>

## UE::Online::FTitleFileEOSGS::EnumerateFiles::__anona52a4ab50102

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 42 · function

```
UE::Online::FTitleFileEOSGS::EnumerateFiles::__anona52a4ab50102(TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp)
```

Лямбда AST · строки 42–53

```
41 Захват лямбды — [this]
43 Объявляет — const FTitleFileEnumerateFiles::Params& Params = InAsyncOp.GetParams();
45 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
47   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
49 Иначе
49   Если (Config.SearchTag.IsEmpty())
51     Вызывает InAsyncOp.SetError(Errors::NotConfigured())
```

<a id="sym-548095"></a>

## UE::Online::FTitleFileEOSGS::EnumerateFiles::__anona52a4ab50202

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 55 · function

```
UE::Online::FTitleFileEOSGS::EnumerateFiles::__anona52a4ab50202(TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp, TPromise<const EOS_TitleStorage_QueryFileListCallbackInfo*>&& Promise)
```

Лямбда AST · строки 55–69

```
54 Захват лямбды — [this]
56 Объявляет — const FTitleFileEnumerateFiles::Params& Params = InAsyncOp.GetParams();
58 Объявляет — const FTCHARToUTF8 Utf8SearchTag(*Config.SearchTag);
59 Объявляет — const char* SearchTagPtr = Utf8SearchTag.Get();
61 Объявляет — EOS_TitleStorage_QueryFileListOptions Options = {};
62 Записывает в Options.ApiVersion значение 1
63 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_QUERYFILELISTOPTIONS_API_LATEST, 1)
64 Записывает в Options.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
65 Записывает в Options.ListOfTagsCount значение 1
66 Записывает в Options.ListOfTags значение &SearchTagPtr
68 Вызывает EOS_Async(EOS_TitleStorage_QueryFileList, TitleStorageHandle, Options, MoveTemp(Promise))
```

<a id="sym-548096"></a>

## UE::Online::FTitleFileEOSGS::EnumerateFiles::__anona52a4ab50302

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 71 · function

```
UE::Online::FTitleFileEOSGS::EnumerateFiles::__anona52a4ab50302(TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp, const EOS_TitleStorage_QueryFileListCallbackInfo* Data)
```

Лямбда AST · строки 71–117

```
70 Захват лямбды — [this]
72 Если (Data->ResultCode != EOS_EResult::EOS_Success)
74   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_TitleStorage_QueryFileList failed with result=[%ls]", *LexToString(Data->ResultCode))
75   Вызывает InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode))
76   Завершает вызов без значения
79 Объявляет — const FTitleFileEnumerateFiles::Params& Params = InAsyncOp.GetParams();
80 Объявляет — const EOS_ProductUserId LocalUserPuid = GetProductUserIdChecked(Params.LocalAccountId);
82 Объявляет — EOS_TitleStorage_GetFileMetadataCountOptions GetCountOptions;
83 Записывает в GetCountOptions.ApiVersion значение 1
84 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_GETFILEMETADATACOUNTOPTIONS_API_LATEST, 1)
85 Записывает в GetCountOptions.LocalUserId значение LocalUserPuid
87 Объявляет — const uint32_t NumFiles = EOS_TitleStorage_GetFileMetadataCount(TitleStorageHandle, &GetCountOptions);
89 Объявляет — TArray<FString> NewEnumeratedFiles;
90 Вызывает NewEnumeratedFiles.Reserve(NumFiles)
92 Цикл — for (uint32_t FileIdx = 0; FileIdx < NumFiles; FileIdx++)
94   Объявляет — EOS_TitleStorage_CopyFileMetadataAtIndexOptions CopyOptions;
95   Записывает в CopyOptions.ApiVersion значение 1
96   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1)
97   Записывает в CopyOptions.LocalUserId значение LocalUserPuid
98   Записывает в CopyOptions.Index значение FileIdx
100   Объявляет — EOS_TitleStorage_FileMetadata* FileMetadata = nullptr;
102   Объявляет — const EOS_EResult Result = EOS_TitleStorage_CopyFileMetadataAtIndex(TitleStorageHandle, &CopyOptions, &FileMetadata);
103   Если (Result != EOS_EResult::EOS_Success)
105     Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_TitleStorage_CopyFileMetadataAtIndex failed with result=[%ls]", *LexToString(Result))
106     Вызывает InAsyncOp.SetError(Errors::FromEOSResult(Result))
107     Завершает вызов без значения
110   Вызывает NewEnumeratedFiles.Emplace(UTF8_TO_TCHAR(FileMetadata->Filename))
112   Вызывает EOS_TitleStorage_FileMetadata_Release(FileMetadata)
115 Вызывает EnumeratedFiles.Emplace(MoveTemp(NewEnumeratedFiles))
116 Вызывает InAsyncOp.SetResult({})
```

<a id="sym-548097"></a>

## UE::Online::FTitleFileEOSGS::GetEnumeratedFiles

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 123 · function

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileEOSGS::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

AST · строки 123–137

```
125 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
127   Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(Errors::InvalidUser())
130 Если (!EnumeratedFiles.IsSet())
133   Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(Errors::InvalidState())
136 Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>({*EnumeratedFiles})
```

<a id="sym-548098"></a>

## UE::Online::FTitleFileReadFileClientData::FTitleFileReadFileClientData

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 143 · function

```
UE::Online::FTitleFileReadFileClientData::FTitleFileReadFileClientData(const FTitleFileContentsRef & InFileContents,PromiseType && InPromise)
```

AST · строки 143–146

```
144 Инициализирует — : FileContents(InFileContents) , Promise(MoveTemp(InPromise))
146 Пустое тело функции.
```

<a id="sym-548099"></a>

## UE::Online::FTitleFileEOSGS::ReadFile

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 152 · function

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileEOSGS::ReadFile(FTitleFileReadFile::Params && InParams)
```

AST · строки 152–226

```
154 Объявляет — static const TCHAR* FileContentsKey = TEXT("FileContents");
155 Объявляет — static const TCHAR* RequestHandleKey = TEXT("RequestHandle");
157 Объявляет — TOnlineAsyncOpRef<FTitleFileReadFile> Op = GetJoinableOp<FTitleFileReadFile>(MoveTemp(InParams));
158 Если (!Op->IsReady())
160   Объявляет — const FTitleFileReadFile::Params& Params = Op->GetParams();
161   Если (Params.Filename.IsEmpty())
163     Вызывает Op->SetError(Errors::InvalidParams())
164     Возвращает Op->GetHandle()
167   Вызывает Op->Then([this](TOnlineAsyncOp<FTitleFileReadFile>& InAsyncOp) { const FTitleFileReadFile::Params& Params = InAsyncOp.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { InAsyncOp.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FTitleFileReadFile>& InAsyncOp, TPromise<const EOS_TitleStorage_ReadFileCallbackInfo*>&& Promise) { const FTitleFileReadFile::Params& Params = InAsyncOp.GetParams(); FTitleFileContentsRef FileContentsRef = MakeShared<FTitleFileContents>(); InAsyncOp.Data.Set<FTitleFileContentsRef>(FileContentsKey, FileContentsRef); const FTCHARToUTF8 Utf8Filename(*Params.Filename); EOS_TitleStorage_ReadFileOptions Options = {}; Options.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_READFILEOPTIONS_API_LATEST, 2); Options.LocalUserId = GetProductUserIdChecked(Params.LocalAccountId); Options.Filename = Utf8Filename.Get(); Options.ReadChunkLengthBytes = Config.ReadChunkLengthBytes; Options.ReadFileDataCallback = &FTitleFileEOSGS::OnReadFileDataStatic; Options.FileTransferProgressCallback = &FTitleFileEOSGS::OnFileTransferProgressStatic; FTitleFileReadFileClientData* ClientData = new FTitleFileReadFileClientData(FileContentsRef, MoveTemp(Promise)); const EOS_HTitleStorageFileTransferRequest RequestHandle = EOS_TitleStorage_ReadFile(TitleStorageHandle, &Options, ClientData, &FTitleFileEOSGS::OnReadFileCompleteStatic); InAsyncOp.Data.Set<EOS_HTitleStorageFileTransferRequest>(RequestHandleKey, RequestHandle); }) .Then([this](TOnlineAsyncOp<FTitleFileReadFile>& InAsyncOp, const EOS_TitleStorage_ReadFileCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { const FTitleFileContentsRef* FileContents = InAsyncOp.Data.Get<FTitleFileContentsRef>(FileContentsKey); if (ensure(FileContents)) { InAsyncOp.SetResult({ *FileContents }); } else { InAsyncOp.SetError(Errors::Unknown()); } } else { UE_LOGF(LogOnlineServices, Warning, "EOS_TitleStorage_ReadFile failed with result=[%ls]", *LexToString(Data->ResultCode)); InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode)); } if (const EOS_HTitleStorageFileTransferRequest* RequestHandle = InAsyncOp.Data.Get<EOS_HTitleStorageFileTransferRequest>(RequestHandleKey)) { EOS_TitleStorageFileTransferRequest_Release(*RequestHandle); } }) .Enqueue(GetSerialQueue())
225 Возвращает Op->GetHandle()
```

<a id="sym-548100"></a>

## UE::Online::FTitleFileEOSGS::ReadFile::__anona52a4ab50402

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 168 · function

```
UE::Online::FTitleFileEOSGS::ReadFile::__anona52a4ab50402(TOnlineAsyncOp<FTitleFileReadFile>& InAsyncOp)
```

Лямбда AST · строки 168–174

```
167 Захват лямбды — [this]
169 Объявляет — const FTitleFileReadFile::Params& Params = InAsyncOp.GetParams();
170 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
172   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
```

<a id="sym-548101"></a>

## UE::Online::FTitleFileEOSGS::ReadFile::__anona52a4ab50502

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 176 · function

```
UE::Online::FTitleFileEOSGS::ReadFile::__anona52a4ab50502(TOnlineAsyncOp<FTitleFileReadFile>& InAsyncOp, TPromise<const EOS_TitleStorage_ReadFileCallbackInfo*>&& Promise)
```

Лямбда AST · строки 176–197

```
175 Захват лямбды — [this]
177 Объявляет — const FTitleFileReadFile::Params& Params = InAsyncOp.GetParams();
179 Объявляет — FTitleFileContentsRef FileContentsRef = MakeShared<FTitleFileContents>();
180 Вызывает InAsyncOp.Data.Set<FTitleFileContentsRef>(FileContentsKey, FileContentsRef)
182 Объявляет — const FTCHARToUTF8 Utf8Filename(*Params.Filename);
184 Объявляет — EOS_TitleStorage_ReadFileOptions Options = {};
185 Записывает в Options.ApiVersion значение 2
186 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_READFILEOPTIONS_API_LATEST, 2)
187 Записывает в Options.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
188 Записывает в Options.Filename значение Utf8Filename.Get()
189 Записывает в Options.ReadChunkLengthBytes значение Config.ReadChunkLengthBytes
190 Записывает в Options.ReadFileDataCallback значение &FTitleFileEOSGS::OnReadFileDataStatic
191 Записывает в Options.FileTransferProgressCallback значение &FTitleFileEOSGS::OnFileTransferProgressStatic
193 Объявляет — FTitleFileReadFileClientData* ClientData = new FTitleFileReadFileClientData(FileContentsRef, MoveTemp(Promise));
195 Объявляет — const EOS_HTitleStorageFileTransferRequest RequestHandle = EOS_TitleStorage_ReadFile(TitleStorageHandle, &Options, ClientData, &FTitleFileEOSGS::OnReadFileCompleteStatic);
196 Вызывает InAsyncOp.Data.Set<EOS_HTitleStorageFileTransferRequest>(RequestHandleKey, RequestHandle)
```

<a id="sym-548102"></a>

## UE::Online::FTitleFileEOSGS::ReadFile::__anona52a4ab50602

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 199 · function

```
UE::Online::FTitleFileEOSGS::ReadFile::__anona52a4ab50602(TOnlineAsyncOp<FTitleFileReadFile>& InAsyncOp, const EOS_TitleStorage_ReadFileCallbackInfo* Data)
```

Лямбда AST · строки 199–222

```
198 Захват лямбды — [this]
200 Если (Data->ResultCode == EOS_EResult::EOS_Success)
202   Объявляет — const FTitleFileContentsRef* FileContents = InAsyncOp.Data.Get<FTitleFileContentsRef>(FileContentsKey);
203   Если (ensure(FileContents))
205     Вызывает InAsyncOp.SetResult({ *FileContents })
207   Иначе
209     Вызывает InAsyncOp.SetError(Errors::Unknown())
212 Иначе
214   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_TitleStorage_ReadFile failed with result=[%ls]", *LexToString(Data->ResultCode))
215   Вызывает InAsyncOp.SetError(Errors::FromEOSResult(Data->ResultCode))
218 Если (const EOS_HTitleStorageFileTransferRequest* RequestHandle = InAsyncOp.Data.Get<EOS_HTitleStorageFileTransferRequest>(RequestHandleKey))
220   Вызывает EOS_TitleStorageFileTransferRequest_Release(*RequestHandle)
```

<a id="sym-548103"></a>

## UE::Online::FTitleFileEOSGS::OnReadFileDataStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 228 · function

```
EOS_TitleStorage_EReadResult EOS_CALL UE::Online::FTitleFileEOSGS::OnReadFileDataStatic(const EOS_TitleStorage_ReadFileDataCallbackInfo * Data)
```

AST · строки 228–244

```
230 Объявляет — FTitleFileReadFileClientData* ClientData = (FTitleFileReadFileClientData*)Data->ClientData;
231 Вызывает check(ClientData)
232 Объявляет — FTitleFileContentsPtr FileContentsPtr = ClientData->FileContents.Pin();
233 Если (ensure(FileContentsPtr))
235   Объявляет — FTitleFileContents& FileContents = *ConstCastSharedPtr<FTitleFileContents>(FileContentsPtr);
237   Вызывает FileContents.Reserve(Data->TotalFileSizeBytes)
238   Вызывает FileContents.Append((uint8*)Data->DataChunk, Data->DataChunkLengthBytes)
240   Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "FTitleFileEOSGS::ReadFile ReadProgress Filename=[%ls] %d/%d", UTF8_TO_TCHAR(Data->Filename), FileContents.Num(), Data->TotalFileSizeBytes)
243 Возвращает EOS_TitleStorage_EReadResult::EOS_TS_RR_ContinueReading
```

<a id="sym-548104"></a>

## UE::Online::FTitleFileEOSGS::OnFileTransferProgressStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 245 · function

```
void EOS_CALL UE::Online::FTitleFileEOSGS::OnFileTransferProgressStatic(const EOS_TitleStorage_FileTransferProgressCallbackInfo * Data)
```

AST · строки 245–248

```
247 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "FTitleFileEOSGS::ReadFile TransferProgress Filename=[%ls] %d/%d", UTF8_TO_TCHAR(Data->Filename), Data->BytesTransferred, Data->TotalFileSizeBytes)
```

<a id="sym-548105"></a>

## UE::Online::FTitleFileEOSGS::OnReadFileCompleteStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/TitleFileEOSGS.cpp, строка 250 · function

```
void EOS_CALL UE::Online::FTitleFileEOSGS::OnReadFileCompleteStatic(const EOS_TitleStorage_ReadFileCallbackInfo * Data)
```

AST · строки 250–259

```
252 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "FTitleFileEOSGS::ReadFile Complete Filename=[%ls]", UTF8_TO_TCHAR(Data->Filename))
254 Объявляет — FTitleFileReadFileClientData* ClientData = (FTitleFileReadFileClientData*)Data->ClientData;
255 Вызывает check(ClientData)
256 Вызывает ClientData->Promise.EmplaceValue(Data)
258 Операция — delete ClientData
```

<a id="sym-548106"></a>

## UE::Online::FUserFileEOSGS::FUserFileEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 19 · function

```
UE::Online::FUserFileEOSGS::FUserFileEOSGS(FOnlineServicesEpicCommon & InServices)
```

AST · строки 19–22

```
20 Инициализирует — : Super(InServices)
21 Пустое тело функции.
```

<a id="sym-548107"></a>

## UE::Online::FUserFileEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 24 · function

```
void UE::Online::FUserFileEOSGS::Initialize()
```

AST · строки 24–30

```
26 Вызывает Super::Initialize()
28 Записывает в PlayerDataStorageHandle значение EOS_Platform_GetPlayerDataStorageInterface(*GetServices<FOnlineServicesEpicCommon>().GetEOSPlatformHandle())
29 Вызывает check(PlayerDataStorageHandle)
```

<a id="sym-548108"></a>

## UE::Online::FUserFileEOSGS::UpdateConfig

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 32 · function

```
void UE::Online::FUserFileEOSGS::UpdateConfig()
```

AST · строки 32–36

```
34 Вызывает Super::UpdateConfig()
35 Вызывает LoadConfig(Config)
```

<a id="sym-548109"></a>

## UE::Online::FUserFileEOSGS::EnumerateFiles

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 38 · function

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileEOSGS::EnumerateFiles(FUserFileEnumerateFiles::Params && InParams)
```

AST · строки 38–124

```
40 Объявляет — TOnlineAsyncOpRef<FUserFileEnumerateFiles> Op = GetJoinableOp<FUserFileEnumerateFiles>(MoveTemp(InParams));
41 Если (!Op->IsReady())
43   Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op) { const FUserFileEnumerateFiles::Params& Params = Op.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op, TPromise<const EOS_PlayerDataStorage_QueryFileListCallbackInfo*>&& Promise) { const FUserFileEnumerateFiles::Params& Params = Op.GetParams(); EOS_PlayerDataStorage_QueryFileListOptions Options = {}; Options.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_QUERYFILELISTOPTIONS_API_LATEST, 2); Options.LocalUserId = GetProductUserIdChecked(Params.LocalAccountId); EOS_Async(EOS_PlayerDataStorage_QueryFileList, PlayerDataStorageHandle, Options, MoveTemp(Promise)); }) .Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op, const EOS_PlayerDataStorage_QueryFileListCallbackInfo* Data) { const FUserFileEnumerateFiles::Params& Params = Op.GetParams(); if (Data->ResultCode != EOS_EResult::EOS_Success && Data->ResultCode != EOS_EResult::EOS_NotFound) { UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_QueryFileList failed with result=[%ls]", *LexToString(Data->ResultCode)); Op.SetError(Errors::FromEOSResult(Data->ResultCode)); return; } const EOS_ProductUserId LocalUserPuid = GetProductUserIdChecked(Params.LocalAccountId); EOS_PlayerDataStorage_GetFileMetadataCountOptions GetCountOptions; GetCountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_GETFILEMETADATACOUNTOPTIONS_API_LATEST, 1); GetCountOptions.LocalUserId = LocalUserPuid; int32_t NumFiles; EOS_EResult Result = EOS_PlayerDataStorage_GetFileMetadataCount(PlayerDataStorageHandle, &GetCountOptions, &NumFiles); if (Result != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_GetFileMetadataCount failed with result=[%ls]", *LexToString(Result)); Op.SetError(Errors::FromEOSResult(Result)); return; } check(NumFiles >= 0); TArray<FString> NewEnumeratedFiles; NewEnumeratedFiles.Reserve(NumFiles); for (int32_t FileIdx = 0; FileIdx < NumFiles; FileIdx++) { EOS_PlayerDataStorage_CopyFileMetadataAtIndexOptions CopyOptions; CopyOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1); CopyOptions.LocalUserId = LocalUserPuid; CopyOptions.Index = FileIdx; EOS_PlayerDataStorage_FileMetadata* FileMetadata = nullptr; Result = EOS_PlayerDataStorage_CopyFileMetadataAtIndex(PlayerDataStorageHandle, &CopyOptions, &FileMetadata); if (Result != EOS_EResult::EOS_Success) { UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_CopyFileMetadataAtIndex failed with result=[%ls]", *LexToString(Result)); Op.SetError(Errors::FromEOSResult(Result)); return; } NewEnumeratedFiles.Emplace(UTF8_TO_TCHAR(FileMetadata->Filename)); EOS_PlayerDataStorage_FileMetadata_Release(FileMetadata); } UserToFiles.Emplace(Params.LocalAccountId, MoveTemp(NewEnumeratedFiles)); Op.SetResult({}); }) .Enqueue(GetSerialQueue())
123 Возвращает Op->GetHandle()
```

<a id="sym-548110"></a>

## UE::Online::FUserFileEOSGS::EnumerateFiles::__anon09bb9eb20102

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 44 · function

```
UE::Online::FUserFileEOSGS::EnumerateFiles::__anon09bb9eb20102(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op)
```

Лямбда AST · строки 44–51

```
43 Захват лямбды — [this]
45 Объявляет — const FUserFileEnumerateFiles::Params& Params = Op.GetParams();
47 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
49   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-548111"></a>

## UE::Online::FUserFileEOSGS::EnumerateFiles::__anon09bb9eb20202

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 53 · function

```
UE::Online::FUserFileEOSGS::EnumerateFiles::__anon09bb9eb20202(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op, TPromise<const EOS_PlayerDataStorage_QueryFileListCallbackInfo*>&& Promise)
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [this]
54 Объявляет — const FUserFileEnumerateFiles::Params& Params = Op.GetParams();
56 Объявляет — EOS_PlayerDataStorage_QueryFileListOptions Options = {};
57 Записывает в Options.ApiVersion значение 2
58 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_QUERYFILELISTOPTIONS_API_LATEST, 2)
59 Записывает в Options.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
61 Вызывает EOS_Async(EOS_PlayerDataStorage_QueryFileList, PlayerDataStorageHandle, Options, MoveTemp(Promise))
```

<a id="sym-548112"></a>

## UE::Online::FUserFileEOSGS::EnumerateFiles::__anon09bb9eb20302

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 64 · function

```
UE::Online::FUserFileEOSGS::EnumerateFiles::__anon09bb9eb20302(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op, const EOS_PlayerDataStorage_QueryFileListCallbackInfo* Data)
```

Лямбда AST · строки 64–120

```
63 Захват лямбды — [this]
65 Объявляет — const FUserFileEnumerateFiles::Params& Params = Op.GetParams();
67 Если (Data->ResultCode != EOS_EResult::EOS_Success && Data->ResultCode != EOS_EResult::EOS_NotFound)
70   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_QueryFileList failed with result=[%ls]", *LexToString(Data->ResultCode))
71   Вызывает Op.SetError(Errors::FromEOSResult(Data->ResultCode))
72   Завершает вызов без значения
75 Объявляет — const EOS_ProductUserId LocalUserPuid = GetProductUserIdChecked(Params.LocalAccountId);
77 Объявляет — EOS_PlayerDataStorage_GetFileMetadataCountOptions GetCountOptions;
78 Записывает в GetCountOptions.ApiVersion значение 1
79 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_GETFILEMETADATACOUNTOPTIONS_API_LATEST, 1)
80 Записывает в GetCountOptions.LocalUserId значение LocalUserPuid
82 Объявляет — int32_t NumFiles;
83 Объявляет — EOS_EResult Result = EOS_PlayerDataStorage_GetFileMetadataCount(PlayerDataStorageHandle, &GetCountOptions, &NumFiles);
84 Если (Result != EOS_EResult::EOS_Success)
86   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_GetFileMetadataCount failed with result=[%ls]", *LexToString(Result))
87   Вызывает Op.SetError(Errors::FromEOSResult(Result))
88   Завершает вызов без значения
91 Вызывает check(NumFiles >= 0)
93 Объявляет — TArray<FString> NewEnumeratedFiles;
94 Вызывает NewEnumeratedFiles.Reserve(NumFiles)
96 Цикл — for (int32_t FileIdx = 0; FileIdx < NumFiles; FileIdx++)
98   Объявляет — EOS_PlayerDataStorage_CopyFileMetadataAtIndexOptions CopyOptions;
99   Записывает в CopyOptions.ApiVersion значение 1
100   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1)
101   Записывает в CopyOptions.LocalUserId значение LocalUserPuid
102   Записывает в CopyOptions.Index значение FileIdx
104   Объявляет — EOS_PlayerDataStorage_FileMetadata* FileMetadata = nullptr;
105   Записывает в Result значение EOS_PlayerDataStorage_CopyFileMetadataAtIndex(PlayerDataStorageHandle, &CopyOptions, &FileMetadata)
106   Если (Result != EOS_EResult::EOS_Success)
108     Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_CopyFileMetadataAtIndex failed with result=[%ls]", *LexToString(Result))
109     Вызывает Op.SetError(Errors::FromEOSResult(Result))
110     Завершает вызов без значения
113   Вызывает NewEnumeratedFiles.Emplace(UTF8_TO_TCHAR(FileMetadata->Filename))
115   Вызывает EOS_PlayerDataStorage_FileMetadata_Release(FileMetadata)
118 Вызывает UserToFiles.Emplace(Params.LocalAccountId, MoveTemp(NewEnumeratedFiles))
119 Вызывает Op.SetResult({})
```

<a id="sym-548113"></a>

## UE::Online::FUserFileEOSGS::GetEnumeratedFiles

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 126 · function

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileEOSGS::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

AST · строки 126–141

```
128 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
130   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidUser())
133 Объявляет — const TArray<FString>* Found = UserToFiles.Find(Params.LocalAccountId);
134 Если (!Found)
137   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidState())
140 Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>({*Found})
```

<a id="sym-548114"></a>

## UE::Online::FUserFileReadFileClientData::FUserFileReadFileClientData

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 147 · function

```
UE::Online::FUserFileReadFileClientData::FUserFileReadFileClientData(const FUserFileContentsRef & InFileContents,PromiseType && InPromise)
```

AST · строки 147–150

```
148 Инициализирует — : FileContents(InFileContents) , Promise(MoveTemp(InPromise))
150 Пустое тело функции.
```

<a id="sym-548115"></a>

## UE::Online::FUserFileEOSGS::ReadFile

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 156 · function

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileEOSGS::ReadFile(FUserFileReadFile::Params && InParams)
```

AST · строки 156–229

```
158 Объявляет — static const TCHAR* FileContentsKey = TEXT("FileContents");
160 Объявляет — TOnlineAsyncOpRef<FUserFileReadFile> Op = GetJoinableOp<FUserFileReadFile>(MoveTemp(InParams));
161 Если (!Op->IsReady())
163   Объявляет — const FUserFileReadFile::Params& Params = Op->GetParams();
164   Если (Params.Filename.IsEmpty())
166     Вызывает Op->SetError(Errors::InvalidParams())
167     Возвращает Op->GetHandle()
170   Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op) { const FUserFileReadFile::Params& Params = Op.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op, TPromise<const EOS_PlayerDataStorage_ReadFileCallbackInfo*>&& Promise) { const FUserFileReadFile::Params& Params = Op.GetParams(); FUserFileContentsRef FileContentsRef = MakeShared<FUserFileContents>(); Op.Data.Set<FUserFileContentsRef>(FileContentsKey, FileContentsRef); const auto Utf8Filename = StringCast<UTF8CHAR>(*Params.Filename); EOS_PlayerDataStorage_ReadFileOptions Options = {}; Options.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_READFILEOPTIONS_API_LATEST, 2); Options.LocalUserId = GetProductUserIdChecked(Params.LocalAccountId); Options.Filename = (const char*)Utf8Filename.Get(); Options.ReadChunkLengthBytes = Config.ChunkLengthBytes; Options.ReadFileDataCallback = &FUserFileEOSGS::OnReadFileDataStatic; Options.FileTransferProgressCallback = &FUserFileEOSGS::OnFileTransferProgressStatic; FUserFileReadFileClientData* ClientData = new FUserFileReadFileClientData(FileContentsRef, MoveTemp(Promise)); const EOS_HPlayerDataStorageFileTransferRequest RequestHandle = EOS_PlayerDataStorage_ReadFile(PlayerDataStorageHandle, &Options, ClientData, &FUserFileEOSGS::OnReadFileCompleteStatic); Op.Data.Set<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey, RequestHandle); }) .Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op, const EOS_PlayerDataStorage_ReadFileCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { const FUserFileContentsRef* FileContents = Op.Data.Get<FUserFileContentsRef>(FileContentsKey); if (ensure(FileContents)) { Op.SetResult({ *FileContents }); } else { Op.SetError(Errors::Unknown()); } } else { UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_ReadFile failed with result=[%ls]", *LexToString(Data->ResultCode)); Op.SetError(Errors::FromEOSResult(Data->ResultCode)); } if (const EOS_HPlayerDataStorageFileTransferRequest* RequestHandle = Op.Data.Get<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey)) { EOS_PlayerDataStorageFileTransferRequest_Release(*RequestHandle); } }) .Enqueue(GetSerialQueue())
228 Возвращает Op->GetHandle()
```

<a id="sym-548116"></a>

## UE::Online::FUserFileEOSGS::ReadFile::__anon09bb9eb20402

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 171 · function

```
UE::Online::FUserFileEOSGS::ReadFile::__anon09bb9eb20402(TOnlineAsyncOp<FUserFileReadFile>& Op)
```

Лямбда AST · строки 171–177

```
170 Захват лямбды — [this]
172 Объявляет — const FUserFileReadFile::Params& Params = Op.GetParams();
173 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
175   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-548117"></a>

## UE::Online::FUserFileEOSGS::ReadFile::__anon09bb9eb20502

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 179 · function

```
UE::Online::FUserFileEOSGS::ReadFile::__anon09bb9eb20502(TOnlineAsyncOp<FUserFileReadFile>& Op, TPromise<const EOS_PlayerDataStorage_ReadFileCallbackInfo*>&& Promise)
```

Лямбда AST · строки 179–200

```
178 Захват лямбды — [this]
180 Объявляет — const FUserFileReadFile::Params& Params = Op.GetParams();
182 Объявляет — FUserFileContentsRef FileContentsRef = MakeShared<FUserFileContents>();
183 Вызывает Op.Data.Set<FUserFileContentsRef>(FileContentsKey, FileContentsRef)
185 Объявляет — const auto Utf8Filename = StringCast<UTF8CHAR>(*Params.Filename);
187 Объявляет — EOS_PlayerDataStorage_ReadFileOptions Options = {};
188 Записывает в Options.ApiVersion значение 2
189 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_READFILEOPTIONS_API_LATEST, 2)
190 Записывает в Options.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
191 Записывает в Options.Filename значение (const char*)Utf8Filename.Get()
192 Записывает в Options.ReadChunkLengthBytes значение Config.ChunkLengthBytes
193 Записывает в Options.ReadFileDataCallback значение &FUserFileEOSGS::OnReadFileDataStatic
194 Записывает в Options.FileTransferProgressCallback значение &FUserFileEOSGS::OnFileTransferProgressStatic
196 Объявляет — FUserFileReadFileClientData* ClientData = new FUserFileReadFileClientData(FileContentsRef, MoveTemp(Promise));
198 Объявляет — const EOS_HPlayerDataStorageFileTransferRequest RequestHandle = EOS_PlayerDataStorage_ReadFile(PlayerDataStorageHandle, &Options, ClientData, &FUserFileEOSGS::OnReadFileCompleteStatic);
199 Вызывает Op.Data.Set<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey, RequestHandle)
```

<a id="sym-548118"></a>

## UE::Online::FUserFileEOSGS::ReadFile::__anon09bb9eb20602

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 202 · function

```
UE::Online::FUserFileEOSGS::ReadFile::__anon09bb9eb20602(TOnlineAsyncOp<FUserFileReadFile>& Op, const EOS_PlayerDataStorage_ReadFileCallbackInfo* Data)
```

Лямбда AST · строки 202–225

```
201 Захват лямбды — [this]
203 Если (Data->ResultCode == EOS_EResult::EOS_Success)
205   Объявляет — const FUserFileContentsRef* FileContents = Op.Data.Get<FUserFileContentsRef>(FileContentsKey);
206   Если (ensure(FileContents))
208     Вызывает Op.SetResult({ *FileContents })
210   Иначе
212     Вызывает Op.SetError(Errors::Unknown())
215 Иначе
217   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_ReadFile failed with result=[%ls]", *LexToString(Data->ResultCode))
218   Вызывает Op.SetError(Errors::FromEOSResult(Data->ResultCode))
221 Если (const EOS_HPlayerDataStorageFileTransferRequest* RequestHandle = Op.Data.Get<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey))
223   Вызывает EOS_PlayerDataStorageFileTransferRequest_Release(*RequestHandle)
```

<a id="sym-548119"></a>

## UE::Online::FUserFileWriteFileClientData::FUserFileWriteFileClientData

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 235 · function

```
UE::Online::FUserFileWriteFileClientData::FUserFileWriteFileClientData(FUserFileContents && InFileContents,PromiseType && InPromise)
```

AST · строки 235–238

```
236 Инициализирует — : FileContents(MoveTemp(InFileContents)) , Promise(MoveTemp(InPromise))
238 Пустое тело функции.
```

<a id="sym-548120"></a>

## UE::Online::FUserFileEOSGS::WriteFile

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 245 · function

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileEOSGS::WriteFile(FUserFileWriteFile::Params && InParams)
```

AST · строки 245–302

```
247 Объявляет — TOnlineAsyncOpRef<FUserFileWriteFile> Op = GetOp<FUserFileWriteFile>(MoveTemp(InParams));
248 Объявляет — const FUserFileWriteFile::Params& Params = Op->GetParams();
250 Если (Params.Filename.IsEmpty())
252   Вызывает Op->SetError(Errors::InvalidParams())
253   Возвращает Op->GetHandle()
256 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileWriteFile>& Op, TPromise<const EOS_PlayerDataStorage_WriteFileCallbackInfo*>&& Promise) { const FUserFileWriteFile::Params& Params = Op.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); Promise.EmplaceValue(); return; } const auto Utf8Filename = StringCast<UTF8CHAR>(*Params.Filename); EOS_PlayerDataStorage_WriteFileOptions Options = {}; Options.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_WRITEFILEOPTIONS_API_LATEST, 2); Options.LocalUserId = GetProductUserIdChecked(Params.LocalAccountId); Options.Filename = (const char*)Utf8Filename.Get(); Options.ChunkLengthBytes = Config.ChunkLengthBytes; Options.WriteFileDataCallback = &FUserFileEOSGS::OnWriteFileDataStatic; Options.FileTransferProgressCallback = &FUserFileEOSGS::OnFileTransferProgressStatic; FUserFileWriteFileClientData* ClientData = new FUserFileWriteFileClientData(MoveTemp(const_cast<FUserFileWriteFile::Params&>(Params).FileContents), MoveTemp(Promise)); const EOS_HPlayerDataStorageFileTransferRequest RequestHandle = EOS_PlayerDataStorage_WriteFile(PlayerDataStorageHandle, &Options, ClientData, &FUserFileEOSGS::OnWriteFileCompleteStatic); Op.Data.Set<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey, RequestHandle); }) .Then([this](TOnlineAsyncOp<FUserFileWriteFile>& Op, const EOS_PlayerDataStorage_WriteFileCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { Op.SetResult({}); } else { UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_WriteFile failed with result=[%ls]", *LexToString(Data->ResultCode)); Op.SetError(Errors::FromEOSResult(Data->ResultCode)); } if (const EOS_HPlayerDataStorageFileTransferRequest* RequestHandle = Op.Data.Get<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey)) { EOS_PlayerDataStorageFileTransferRequest_Release(*RequestHandle); } }) .Enqueue(GetSerialQueue())
301 Возвращает Op->GetHandle()
```

<a id="sym-548121"></a>

## UE::Online::FUserFileEOSGS::WriteFile::__anon09bb9eb20702

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 257 · function

```
UE::Online::FUserFileEOSGS::WriteFile::__anon09bb9eb20702(TOnlineAsyncOp<FUserFileWriteFile>& Op, TPromise<const EOS_PlayerDataStorage_WriteFileCallbackInfo*>&& Promise)
```

Лямбда AST · строки 257–282

```
256 Захват лямбды — [this]
258 Объявляет — const FUserFileWriteFile::Params& Params = Op.GetParams();
260 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
262   Вызывает Op.SetError(Errors::InvalidUser())
263   Вызывает Promise.EmplaceValue()
264   Завершает вызов без значения
267 Объявляет — const auto Utf8Filename = StringCast<UTF8CHAR>(*Params.Filename);
269 Объявляет — EOS_PlayerDataStorage_WriteFileOptions Options = {};
270 Записывает в Options.ApiVersion значение 2
271 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_WRITEFILEOPTIONS_API_LATEST, 2)
272 Записывает в Options.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
273 Записывает в Options.Filename значение (const char*)Utf8Filename.Get()
274 Записывает в Options.ChunkLengthBytes значение Config.ChunkLengthBytes
275 Записывает в Options.WriteFileDataCallback значение &FUserFileEOSGS::OnWriteFileDataStatic
276 Записывает в Options.FileTransferProgressCallback значение &FUserFileEOSGS::OnFileTransferProgressStatic
278 Объявляет — FUserFileWriteFileClientData* ClientData = new FUserFileWriteFileClientData(MoveTemp(const_cast<FUserFileWriteFile::Params&>(Params).FileContents), MoveTemp(Promise));
280 Объявляет — const EOS_HPlayerDataStorageFileTransferRequest RequestHandle = EOS_PlayerDataStorage_WriteFile(PlayerDataStorageHandle, &Options, ClientData, &FUserFileEOSGS::OnWriteFileCompleteStatic);
281 Вызывает Op.Data.Set<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey, RequestHandle)
```

<a id="sym-548122"></a>

## UE::Online::FUserFileEOSGS::WriteFile::__anon09bb9eb20802

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 284 · function

```
UE::Online::FUserFileEOSGS::WriteFile::__anon09bb9eb20802(TOnlineAsyncOp<FUserFileWriteFile>& Op, const EOS_PlayerDataStorage_WriteFileCallbackInfo* Data)
```

Лямбда AST · строки 284–299

```
283 Захват лямбды — [this]
285 Если (Data->ResultCode == EOS_EResult::EOS_Success)
287   Вызывает Op.SetResult({})
289 Иначе
291   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_WriteFile failed with result=[%ls]", *LexToString(Data->ResultCode))
292   Вызывает Op.SetError(Errors::FromEOSResult(Data->ResultCode))
295 Если (const EOS_HPlayerDataStorageFileTransferRequest* RequestHandle = Op.Data.Get<EOS_HPlayerDataStorageFileTransferRequest>(RequestHandleKey))
297   Вызывает EOS_PlayerDataStorageFileTransferRequest_Release(*RequestHandle)
```

<a id="sym-548123"></a>

## UE::Online::FUserFileEOSGS::CopyFile

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 304 · function

```
TOnlineAsyncOpHandle<FUserFileCopyFile> UE::Online::FUserFileEOSGS::CopyFile(FUserFileCopyFile::Params && InParams)
```

AST · строки 304–352

```
306 Объявляет — TOnlineAsyncOpRef<FUserFileCopyFile> Op = GetOp<FUserFileCopyFile>(MoveTemp(InParams));
307 Объявляет — const FUserFileCopyFile::Params& Params = Op->GetParams();
309 Если (Params.SourceFilename.IsEmpty() || Params.TargetFilename.IsEmpty())
311   Вызывает Op->SetError(Errors::InvalidParams())
312   Возвращает Op->GetHandle()
315 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileCopyFile>& Op, TPromise<const EOS_PlayerDataStorage_DuplicateFileCallbackInfo*>&& Promise) { const FUserFileCopyFile::Params& Params = Op.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); Promise.EmplaceValue(); return; } const auto Utf8SourceFilename = StringCast<UTF8CHAR>(*Params.SourceFilename); const auto Utf8TargetFilename = StringCast<UTF8CHAR>(*Params.TargetFilename); EOS_PlayerDataStorage_DuplicateFileOptions Options = {}; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_DUPLICATEFILEOPTIONS_API_LATEST, 1); Options.LocalUserId = GetProductUserIdChecked(Params.LocalAccountId); Options.SourceFilename = (const char*)Utf8SourceFilename.Get(); Options.DestinationFilename = (const char*)Utf8TargetFilename.Get(); EOS_Async(EOS_PlayerDataStorage_DuplicateFile, PlayerDataStorageHandle, Options, MoveTemp(Promise)); }) .Then([this](TOnlineAsyncOp<FUserFileCopyFile>& Op, const EOS_PlayerDataStorage_DuplicateFileCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { Op.SetResult({}); } else { UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_DuplicateFile failed with result=[%ls]", *LexToString(Data->ResultCode)); Op.SetError(Errors::FromEOSResult(Data->ResultCode)); } }) .Enqueue(GetSerialQueue())
351 Возвращает Op->GetHandle()
```

<a id="sym-548124"></a>

## UE::Online::FUserFileEOSGS::CopyFile::__anon09bb9eb20902

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 316 · function

```
UE::Online::FUserFileEOSGS::CopyFile::__anon09bb9eb20902(TOnlineAsyncOp<FUserFileCopyFile>& Op, TPromise<const EOS_PlayerDataStorage_DuplicateFileCallbackInfo*>&& Promise)
```

Лямбда AST · строки 316–337

```
315 Захват лямбды — [this]
317 Объявляет — const FUserFileCopyFile::Params& Params = Op.GetParams();
319 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
321   Вызывает Op.SetError(Errors::InvalidUser())
322   Вызывает Promise.EmplaceValue()
323   Завершает вызов без значения
326 Объявляет — const auto Utf8SourceFilename = StringCast<UTF8CHAR>(*Params.SourceFilename);
327 Объявляет — const auto Utf8TargetFilename = StringCast<UTF8CHAR>(*Params.TargetFilename);
329 Объявляет — EOS_PlayerDataStorage_DuplicateFileOptions Options = {};
330 Записывает в Options.ApiVersion значение 1
331 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_DUPLICATEFILEOPTIONS_API_LATEST, 1)
332 Записывает в Options.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
333 Записывает в Options.SourceFilename значение (const char*)Utf8SourceFilename.Get()
334 Записывает в Options.DestinationFilename значение (const char*)Utf8TargetFilename.Get()
336 Вызывает EOS_Async(EOS_PlayerDataStorage_DuplicateFile, PlayerDataStorageHandle, Options, MoveTemp(Promise))
```

<a id="sym-548125"></a>

## UE::Online::FUserFileEOSGS::CopyFile::__anon09bb9eb20a02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 339 · function

```
UE::Online::FUserFileEOSGS::CopyFile::__anon09bb9eb20a02(TOnlineAsyncOp<FUserFileCopyFile>& Op, const EOS_PlayerDataStorage_DuplicateFileCallbackInfo* Data)
```

Лямбда AST · строки 339–349

```
338 Захват лямбды — [this]
340 Если (Data->ResultCode == EOS_EResult::EOS_Success)
342   Вызывает Op.SetResult({})
344 Иначе
346   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_DuplicateFile failed with result=[%ls]", *LexToString(Data->ResultCode))
347   Вызывает Op.SetError(Errors::FromEOSResult(Data->ResultCode))
```

<a id="sym-548126"></a>

## UE::Online::FUserFileEOSGS::DeleteFile

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 354 · function

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileEOSGS::DeleteFile(FUserFileDeleteFile::Params && InParams)
```

AST · строки 354–400

```
356 Объявляет — TOnlineAsyncOpRef<FUserFileDeleteFile> Op = GetOp<FUserFileDeleteFile>(MoveTemp(InParams));
357 Объявляет — const FUserFileDeleteFile::Params& Params = Op->GetParams();
359 Если (Params.Filename.IsEmpty())
361   Вызывает Op->SetError(Errors::InvalidParams())
362   Возвращает Op->GetHandle()
365 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileDeleteFile>& Op, TPromise<const EOS_PlayerDataStorage_DeleteFileCallbackInfo*>&& Promise) { const FUserFileDeleteFile::Params& Params = Op.GetParams(); if (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); Promise.EmplaceValue(); return; } const auto Utf8Filename = StringCast<UTF8CHAR>(*Params.Filename); EOS_PlayerDataStorage_DeleteFileOptions Options = {}; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_DELETEFILEOPTIONS_API_LATEST, 1); Options.LocalUserId = GetProductUserIdChecked(Params.LocalAccountId); Options.Filename = (const char*)Utf8Filename.Get(); EOS_Async(EOS_PlayerDataStorage_DeleteFile, PlayerDataStorageHandle, Options, MoveTemp(Promise)); }) .Then([this](TOnlineAsyncOp<FUserFileDeleteFile>& Op, const EOS_PlayerDataStorage_DeleteFileCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { Op.SetResult({}); } else { UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_DeleteFile failed with result=[%ls]", *LexToString(Data->ResultCode)); Op.SetError(Errors::FromEOSResult(Data->ResultCode)); } }) .Enqueue(GetSerialQueue())
399 Возвращает Op->GetHandle()
```

<a id="sym-548127"></a>

## UE::Online::FUserFileEOSGS::DeleteFile::__anon09bb9eb20b02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 366 · function

```
UE::Online::FUserFileEOSGS::DeleteFile::__anon09bb9eb20b02(TOnlineAsyncOp<FUserFileDeleteFile>& Op, TPromise<const EOS_PlayerDataStorage_DeleteFileCallbackInfo*>&& Promise)
```

Лямбда AST · строки 366–385

```
365 Захват лямбды — [this]
367 Объявляет — const FUserFileDeleteFile::Params& Params = Op.GetParams();
369 Если (!Services.Get<IAuth>()->IsLoggedIn(Params.LocalAccountId))
371   Вызывает Op.SetError(Errors::InvalidUser())
372   Вызывает Promise.EmplaceValue()
373   Завершает вызов без значения
376 Объявляет — const auto Utf8Filename = StringCast<UTF8CHAR>(*Params.Filename);
378 Объявляет — EOS_PlayerDataStorage_DeleteFileOptions Options = {};
379 Записывает в Options.ApiVersion значение 1
380 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_DELETEFILEOPTIONS_API_LATEST, 1)
381 Записывает в Options.LocalUserId значение GetProductUserIdChecked(Params.LocalAccountId)
382 Записывает в Options.Filename значение (const char*)Utf8Filename.Get()
384 Вызывает EOS_Async(EOS_PlayerDataStorage_DeleteFile, PlayerDataStorageHandle, Options, MoveTemp(Promise))
```

<a id="sym-548128"></a>

## UE::Online::FUserFileEOSGS::DeleteFile::__anon09bb9eb20c02

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 387 · function

```
UE::Online::FUserFileEOSGS::DeleteFile::__anon09bb9eb20c02(TOnlineAsyncOp<FUserFileDeleteFile>& Op, const EOS_PlayerDataStorage_DeleteFileCallbackInfo* Data)
```

Лямбда AST · строки 387–397

```
386 Захват лямбды — [this]
388 Если (Data->ResultCode == EOS_EResult::EOS_Success)
390   Вызывает Op.SetResult({})
392 Иначе
394   Вызывает UE_LOGF(LogOnlineServices, Warning, "EOS_PlayerDataStorage_DeleteFile failed with result=[%ls]", *LexToString(Data->ResultCode))
395   Вызывает Op.SetError(Errors::FromEOSResult(Data->ResultCode))
```

<a id="sym-548129"></a>

## UE::Online::FUserFileEOSGS::OnReadFileDataStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 402 · function

```
EOS_PlayerDataStorage_EReadResult EOS_CALL UE::Online::FUserFileEOSGS::OnReadFileDataStatic(const EOS_PlayerDataStorage_ReadFileDataCallbackInfo * Data)
```

AST · строки 402–418

```
404 Объявляет — FUserFileReadFileClientData* ClientData = (FUserFileReadFileClientData*)Data->ClientData;
405 Вызывает check(ClientData)
406 Объявляет — FUserFileContentsPtr FileContentsPtr = ClientData->FileContents.Pin();
407 Если (ensure(FileContentsPtr))
409   Объявляет — FUserFileContents& FileContents = *ConstCastSharedPtr<FUserFileContents>(FileContentsPtr);
411   Вызывает FileContents.Reserve(Data->TotalFileSizeBytes)
412   Вызывает FileContents.Append((uint8*)Data->DataChunk, Data->DataChunkLengthBytes)
414   Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "EOS_PlayerDataStorage_ReadFile Progress Filename=[%ls] %d/%d", UTF8_TO_TCHAR(Data->Filename), FileContents.Num(), Data->TotalFileSizeBytes)
417 Возвращает EOS_PlayerDataStorage_EReadResult::EOS_RR_ContinueReading
```

<a id="sym-548130"></a>

## UE::Online::FUserFileEOSGS::OnReadFileCompleteStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 420 · function

```
void EOS_CALL UE::Online::FUserFileEOSGS::OnReadFileCompleteStatic(const EOS_PlayerDataStorage_ReadFileCallbackInfo * Data)
```

AST · строки 420–429

```
422 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "EOS_PlayerDataStorage_ReadFile Complete Filename=[%ls]", UTF8_TO_TCHAR(Data->Filename))
424 Объявляет — FUserFileReadFileClientData* ClientData = (FUserFileReadFileClientData*)Data->ClientData;
425 Вызывает check(ClientData)
426 Вызывает ClientData->Promise.EmplaceValue(Data)
428 Операция — delete ClientData
```

<a id="sym-548131"></a>

## UE::Online::FUserFileEOSGS::OnWriteFileDataStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 431 · function

```
EOS_PlayerDataStorage_EWriteResult EOS_CALL UE::Online::FUserFileEOSGS::OnWriteFileDataStatic(const EOS_PlayerDataStorage_WriteFileDataCallbackInfo * Data,void * OutDataBuffer,uint32_t * OutDataWritten)
```

AST · строки 431–459

```
433 Объявляет — FUserFileWriteFileClientData* ClientData = (FUserFileWriteFileClientData*)Data->ClientData;
434 Вызывает check(ClientData)
436 Объявляет — const FUserFileContents& FileContents = ClientData->FileContents;
438 Объявляет — const uint32_t BytesWrittenBefore = ClientData->BytesWritten;
439 Объявляет — const uint32_t BytesRemaining = FileContents.Num() - BytesWrittenBefore;
440 Объявляет — const uint32_t BytesToWrite = FMath::Min(Data->DataBufferLengthBytes, BytesRemaining);
442 Вызывает FMemory::Memcpy(OutDataBuffer, FileContents.GetData() + BytesWrittenBefore, BytesToWrite)
443 Записывает в *OutDataWritten значение BytesToWrite
445 Объявляет — const uint32_t BytesWrittenTotal = BytesWrittenBefore + BytesToWrite;
446 Записывает в ClientData->BytesWritten значение BytesWrittenTotal
448 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "EOS_PlayerDataStorage_WriteFile Progress Filename=[%ls] %d/%d", UTF8_TO_TCHAR(Data->Filename), BytesWrittenTotal, FileContents.Num())
450 Объявляет — const bool bDone = BytesWrittenTotal == FileContents.Num();
451 Если (bDone)
453   Возвращает EOS_PlayerDataStorage_EWriteResult::EOS_WR_CompleteRequest
455 Иначе
457   Возвращает EOS_PlayerDataStorage_EWriteResult::EOS_WR_ContinueWriting
```

<a id="sym-548132"></a>

## UE::Online::FUserFileEOSGS::OnWriteFileCompleteStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 461 · function

```
void EOS_CALL UE::Online::FUserFileEOSGS::OnWriteFileCompleteStatic(const EOS_PlayerDataStorage_WriteFileCallbackInfo * Data)
```

AST · строки 461–470

```
463 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "EOS_PlayerDataStorage_WriteFile Complete Filename=[%ls]", UTF8_TO_TCHAR(Data->Filename))
465 Объявляет — FUserFileWriteFileClientData* ClientData = (FUserFileWriteFileClientData*)Data->ClientData;
466 Вызывает check(ClientData)
467 Вызывает ClientData->Promise.EmplaceValue(Data)
469 Операция — delete ClientData
```

<a id="sym-548133"></a>

## UE::Online::FUserFileEOSGS::OnFileTransferProgressStatic

Plugins/Online/OnlineServicesEOSGS/Source/Private/Online/UserFileEOSGS.cpp, строка 472 · function

```
void EOS_CALL UE::Online::FUserFileEOSGS::OnFileTransferProgressStatic(const EOS_PlayerDataStorage_FileTransferProgressCallbackInfo * Data)
```

AST · строки 472–475

```
474 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "FUserFileEOSGS TransferProgress Filename=[%ls] %d/%d", UTF8_TO_TCHAR(Data->Filename), Data->BytesTransferred, Data->TotalFileSizeBytes)
```

<a id="sym-548134"></a>

## UE::Online::FAchievementsEOSGS::FAchievementsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 22 · prototype

```
UE::Online::FAchievementsEOSGS::FAchievementsEOSGS(FOnlineServicesEpicCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0548.md#sym-547495)

<a id="sym-548135"></a>

## UE::Online::FAchievementsEOSGS::~FAchievementsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 23 · prototype

```
UE::Online::FAchievementsEOSGS::~FAchievementsEOSGS()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548136"></a>

## UE::Online::FAchievementsEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 26 · prototype

```
void UE::Online::FAchievementsEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547496)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548137"></a>

## UE::Online::FAchievementsEOSGS::Shutdown

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 27 · prototype

```
void UE::Online::FAchievementsEOSGS::Shutdown()
```

[Разбор связанной реализации](symbols-0548.md#sym-547497)

<a id="sym-548138"></a>

## UE::Online::FAchievementsEOSGS::QueryAchievementDefinitions

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 30 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsEOSGS::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547498)

Комментарий исходника

```
IAchievements
```

<a id="sym-548139"></a>

## UE::Online::FAchievementsEOSGS::GetAchievementIds

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 31 · prototype

```
TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsEOSGS::GetAchievementIds(FGetAchievementIds::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547502)

<a id="sym-548140"></a>

## UE::Online::FAchievementsEOSGS::GetAchievementDefinition

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 32 · prototype

```
TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsEOSGS::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547503)

<a id="sym-548141"></a>

## UE::Online::FAchievementsEOSGS::QueryAchievementStates

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 33 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsEOSGS::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547504)

<a id="sym-548142"></a>

## UE::Online::FAchievementsEOSGS::GetAchievementState

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 34 · prototype

```
TOnlineResult<FGetAchievementState> UE::Online::FAchievementsEOSGS::GetAchievementState(FGetAchievementState::Params && Params) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547508)

<a id="sym-548143"></a>

## UE::Online::FAchievementsEOSGS::UnlockAchievements

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 35 · prototype

```
TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::FAchievementsEOSGS::UnlockAchievements(FUnlockAchievements::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547509)

<a id="sym-548144"></a>

## UE::Online::FAchievementsEOSGS::HandleAchievementsUnlocked

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 38 · prototype

```
void UE::Online::FAchievementsEOSGS::HandleAchievementsUnlocked(const EOS_Achievements_OnAchievementsUnlockedCallbackV2Info * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547513)

<a id="sym-548145"></a>

## UE::Online::FAchievementsEOSGS::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AchievementsEOSGS.h, строка 40 · prototype

```
FAccountId UE::Online::FAchievementsEOSGS::FindAccountId(const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547514)

<a id="sym-548146"></a>

## UE::Online::FAccountInfoRegistryEOS::~FAccountInfoRegistryEOS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 179 · prototype

```
UE::Online::FAccountInfoRegistryEOS::~FAccountInfoRegistryEOS()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548147"></a>

## UE::Online::FAccountInfoRegistryEOS::Find

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 181 · prototype

```
TSharedPtr<FAccountInfoEOS> UE::Online::FAccountInfoRegistryEOS::Find(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547534)

<a id="sym-548148"></a>

## UE::Online::FAccountInfoRegistryEOS::Find

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 182 · prototype

```
TSharedPtr<FAccountInfoEOS> UE::Online::FAccountInfoRegistryEOS::Find(FAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547535)

<a id="sym-548149"></a>

## UE::Online::FAccountInfoRegistryEOS::Find

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 183 · prototype

```
TSharedPtr<FAccountInfoEOS> UE::Online::FAccountInfoRegistryEOS::Find(EOS_EpicAccountId EpicAccountId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547536)

<a id="sym-548150"></a>

## UE::Online::FAccountInfoRegistryEOS::Find

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 184 · prototype

```
TSharedPtr<FAccountInfoEOS> UE::Online::FAccountInfoRegistryEOS::Find(EOS_ProductUserId ProductUserId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547537)

<a id="sym-548151"></a>

## UE::Online::FAccountInfoRegistryEOS::Register

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 186 · prototype

```
void UE::Online::FAccountInfoRegistryEOS::Register(const TSharedRef<FAccountInfoEOS> & UserAuthData)
```

[Разбор связанной реализации](symbols-0548.md#sym-547538)

<a id="sym-548152"></a>

## UE::Online::FAccountInfoRegistryEOS::Unregister

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 187 · prototype

```
void UE::Online::FAccountInfoRegistryEOS::Unregister(FAccountId AccountId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547539)

<a id="sym-548153"></a>

## UE::Online::FAccountInfoRegistryEOS::DoRegister

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 190 · prototype

```
void UE::Online::FAccountInfoRegistryEOS::DoRegister(const TSharedRef<FAccountInfo> & AccountInfo)
```

[Разбор связанной реализации](symbols-0548.md#sym-547540)

<a id="sym-548154"></a>

## UE::Online::FAccountInfoRegistryEOS::DoUnregister

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 191 · prototype

```
void UE::Online::FAccountInfoRegistryEOS::DoUnregister(const TSharedRef<FAccountInfo> & AccountInfo)
```

[Разбор связанной реализации](symbols-0548.md#sym-547541)

<a id="sym-548155"></a>

## UE::Online::FAuthEOSGS::FAuthEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 203 · prototype

```
UE::Online::FAuthEOSGS::FAuthEOSGS(FOnlineServicesCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0548.md#sym-547542)

<a id="sym-548156"></a>

## UE::Online::FAuthEOSGS::~FAuthEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 204 · prototype

```
UE::Online::FAuthEOSGS::~FAuthEOSGS()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548157"></a>

## UE::Online::FAuthEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 207 · prototype

```
void UE::Online::FAuthEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547543)

Комментарий исходника

```
Begin IOnlineComponent
```

<a id="sym-548158"></a>

## UE::Online::FAuthEOSGS::PreShutdown

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 211 · prototype

```
void UE::Online::FAuthEOSGS::PreShutdown()
```

[Разбор связанной реализации](symbols-0548.md#sym-547544)

Комментарий исходника

```
Begin IAuth
```

<a id="sym-548159"></a>

## UE::Online::FAuthEOSGS::Login

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 212 · prototype

```
TOnlineAsyncOpHandle<FAuthLogin> UE::Online::FAuthEOSGS::Login(FAuthLogin::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547545)

<a id="sym-548160"></a>

## UE::Online::FAuthEOSGS::Logout

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 213 · prototype

```
TOnlineAsyncOpHandle<FAuthLogout> UE::Online::FAuthEOSGS::Logout(FAuthLogout::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547557)

<a id="sym-548161"></a>

## UE::Online::FAuthEOSGS::QueryVerifiedAuthTicket

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 214 · prototype

```
TOnlineAsyncOpHandle<FAuthQueryVerifiedAuthTicket> UE::Online::FAuthEOSGS::QueryVerifiedAuthTicket(FAuthQueryVerifiedAuthTicket::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547566)

<a id="sym-548162"></a>

## UE::Online::FAuthEOSGS::CancelVerifiedAuthTicket

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 215 · prototype

```
TOnlineAsyncOpHandle<FAuthCancelVerifiedAuthTicket> UE::Online::FAuthEOSGS::CancelVerifiedAuthTicket(FAuthCancelVerifiedAuthTicket::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547567)

<a id="sym-548163"></a>

## UE::Online::FAuthEOSGS::BeginVerifiedAuthSession

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 216 · prototype

```
TOnlineAsyncOpHandle<FAuthBeginVerifiedAuthSession> UE::Online::FAuthEOSGS::BeginVerifiedAuthSession(FAuthBeginVerifiedAuthSession::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547568)

<a id="sym-548164"></a>

## UE::Online::FAuthEOSGS::EndVerifiedAuthSession

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 217 · prototype

```
TOnlineAsyncOpHandle<FAuthEndVerifiedAuthSession> UE::Online::FAuthEOSGS::EndVerifiedAuthSession(FAuthEndVerifiedAuthSession::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547570)

<a id="sym-548165"></a>

## UE::Online::FAuthEOSGS::GetRelyingParty

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 218 · prototype

```
TOnlineResult<FAuthGetRelyingParty> UE::Online::FAuthEOSGS::GetRelyingParty(FAuthGetRelyingParty::Params && Params) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547569)

<a id="sym-548166"></a>

## UE::Online::FAuthEOSGS::LoginEASImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 224 · prototype

```
TFuture<TDefaultErrorResult<FAuthLoginEASImpl>> UE::Online::FAuthEOSGS::LoginEASImpl(const FAuthLoginEASImpl::Params & LoginParams)
```

[Разбор связанной реализации](symbols-0548.md#sym-547571)

<a id="sym-548167"></a>

## UE::Online::FAuthEOSGS::LogoutEASImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 225 · prototype

```
TFuture<TDefaultErrorResult<FAuthLogoutEASImpl>> UE::Online::FAuthEOSGS::LogoutEASImpl(const FAuthLogoutEASImpl::Params & LogoutParams)
```

[Разбор связанной реализации](symbols-0548.md#sym-547575)

<a id="sym-548168"></a>

## UE::Online::FAuthEOSGS::GetExternalAuthTokenImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 226 · prototype

```
TDefaultErrorResult<FAuthGetExternalAuthTokenImpl> UE::Online::FAuthEOSGS::GetExternalAuthTokenImpl(const FAuthGetExternalAuthTokenImpl::Params & Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547577)

<a id="sym-548169"></a>

## UE::Online::FAuthEOSGS::LoginConnectImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 227 · prototype

```
TFuture<TDefaultErrorResult<FAuthLoginConnectImpl>> UE::Online::FAuthEOSGS::LoginConnectImpl(const FAuthLoginConnectImpl::Params & LoginParams)
```

[Разбор связанной реализации](symbols-0548.md#sym-547578)

<a id="sym-548170"></a>

## UE::Online::FAuthEOSGS::LogoutConnectImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 228 · prototype

```
TFuture<TDefaultErrorResult<FAuthLogoutConnectImpl>> UE::Online::FAuthEOSGS::LogoutConnectImpl(const FAuthLogoutConnectImpl::Params & LogoutParams)
```

[Разбор связанной реализации](symbols-0548.md#sym-547581)

<a id="sym-548171"></a>

## UE::Online::FAuthEOSGS::ConnectLoginRecoveryImplOp

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 229 · prototype

```
TOnlineAsyncOpHandle<FAuthConnectLoginRecoveryImpl> UE::Online::FAuthEOSGS::ConnectLoginRecoveryImplOp(FAuthConnectLoginRecoveryImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547583)

<a id="sym-548172"></a>

## UE::Online::FAuthEOSGS::HandleConnectLoginStatusChangedImplOp

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 230 · prototype

```
TOnlineAsyncOpHandle<FAuthHandleConnectLoginStatusChangedImpl> UE::Online::FAuthEOSGS::HandleConnectLoginStatusChangedImplOp(FAuthHandleConnectLoginStatusChangedImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547589)

<a id="sym-548173"></a>

## UE::Online::FAuthEOSGS::HandleConnectAuthNotifyExpirationImplOp

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 231 · prototype

```
TOnlineAsyncOpHandle<FAuthHandleConnectAuthNotifyExpirationImpl> UE::Online::FAuthEOSGS::HandleConnectAuthNotifyExpirationImplOp(FAuthHandleConnectAuthNotifyExpirationImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547592)

<a id="sym-548174"></a>

## UE::Online::FAuthEOSGS::HandleEASLoginStatusChangedImplOp

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 232 · prototype

```
TOnlineAsyncOpHandle<FAuthHandleEASLoginStatusChangedImpl> UE::Online::FAuthEOSGS::HandleEASLoginStatusChangedImplOp(FAuthHandleEASLoginStatusChangedImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547595)

<a id="sym-548175"></a>

## UE::Online::FAuthEOSGS::RegisterHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 236 · prototype

```
void UE::Online::FAuthEOSGS::RegisterHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547598)

Комментарий исходника

```
Service event handling.
```

<a id="sym-548176"></a>

## UE::Online::FAuthEOSGS::UnregisterHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 237 · prototype

```
void UE::Online::FAuthEOSGS::UnregisterHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547599)

<a id="sym-548177"></a>

## UE::Online::FAuthEOSGS::OnConnectLoginStatusChanged

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 238 · prototype

```
void UE::Online::FAuthEOSGS::OnConnectLoginStatusChanged(const EOS_Connect_LoginStatusChangedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547600)

<a id="sym-548178"></a>

## UE::Online::FAuthEOSGS::OnConnectAuthNotifyExpiration

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 239 · prototype

```
void UE::Online::FAuthEOSGS::OnConnectAuthNotifyExpiration(const EOS_Connect_AuthExpirationCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547601)

<a id="sym-548179"></a>

## UE::Online::FAuthEOSGS::OnEASLoginStatusChanged

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 240 · prototype

```
void UE::Online::FAuthEOSGS::OnEASLoginStatusChanged(const EOS_Auth_LoginStatusChangedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547602)

<a id="sym-548180"></a>

## UE::Online::FAuthEOSGS::CheckMetadata

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 262 · prototype

```
void UE::Online::FAuthEOSGS::CheckMetadata()
```

[Разбор связанной реализации](symbols-0548.md#sym-547603)

<a id="sym-548181"></a>

## UE::Online::FAuthEOSGS::GetAccountInfoRegistry

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 265 · prototype

```
const FAccountInfoRegistry & UE::Online::FAuthEOSGS::GetAccountInfoRegistry() const
```

[Разбор связанной реализации](symbols-0548.md#sym-547620)

<a id="sym-548182"></a>

## UE::Online::FAuthEOSGS::InitializeConnectLoginRecoveryTimer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 267 · prototype

```
void UE::Online::FAuthEOSGS::InitializeConnectLoginRecoveryTimer(const TSharedRef<FAccountInfoEOS> & UserAuthData)
```

[Разбор связанной реализации](symbols-0548.md#sym-547621)

<a id="sym-548183"></a>

## UE::Online::FAuthEOSGS::CreateAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 269 · prototype

```
FAccountId UE::Online::FAuthEOSGS::CreateAccountId(const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547623)

<a id="sym-548184"></a>

## UE::Online::FAuthEOSGS::GetUserScopedData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 271 · prototype

```
FUserScopedData * UE::Online::FAuthEOSGS::GetUserScopedData(FPlatformUserId PlatformUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547624)

<a id="sym-548185"></a>

## UE::Online::FAuthEOSGS::GetUserScopedData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 272 · prototype

```
const FUserScopedData * UE::Online::FAuthEOSGS::GetUserScopedData(FPlatformUserId PlatformUserId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-548186"></a>

## UE::Online::FAuthEOSGS::GetOrCreateUserScopedData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/AuthEOSGS.h, строка 273 · prototype

```
FUserScopedData * UE::Online::FAuthEOSGS::GetOrCreateUserScopedData(FPlatformUserId PlatformUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547626)

<a id="sym-548187"></a>

## UE::Online::FEpicProductUserIdResolverEOSGS::FEpicProductUserIdResolverEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/EpicProductUserIdResolverEOSGS.h, строка 13 · prototype

```
UE::Online::FEpicProductUserIdResolverEOSGS::FEpicProductUserIdResolverEOSGS(class FOnlineServicesEOSGS & InServices)
```

[Разбор связанной реализации](symbols-0548.md#sym-547627)

<a id="sym-548188"></a>

## UE::Online::FEpicProductUserIdResolverEOSGS::ResolveAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/EpicProductUserIdResolverEOSGS.h, строка 16 · prototype

```
TFuture<FAccountId> UE::Online::FEpicProductUserIdResolverEOSGS::ResolveAccountId(const FAccountId LocalAccountId,const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547628)

Комментарий исходника

```
Begin IEpicProductUserIdResolver
```

<a id="sym-548189"></a>

## UE::Online::FEpicProductUserIdResolverEOSGS::ResolveAccountIds

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/EpicProductUserIdResolverEOSGS.h, строка 17 · prototype

```
TFuture<TArray<FAccountId>> UE::Online::FEpicProductUserIdResolverEOSGS::ResolveAccountIds(const FAccountId LocalAccountId,const TArray<EOS_ProductUserId> & ProductUserIds)
```

[Разбор связанной реализации](symbols-0548.md#sym-547629)

<a id="sym-548190"></a>

## UE::Online::FExternalUIEOSGS::FExternalUIEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 42 · prototype

```
UE_API UE::Online::FExternalUIEOSGS::FExternalUIEOSGS(FOnlineServicesEpicCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0548.md#sym-547630)

<a id="sym-548191"></a>

## UE::Online::FExternalUIEOSGS::~FExternalUIEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 43 · prototype

```
UE_API UE::Online::FExternalUIEOSGS::~FExternalUIEOSGS()
```

[Разбор связанной реализации](symbols-0548.md#sym-547631)

<a id="sym-548192"></a>

## UE::Online::FExternalUIEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 45 · prototype

```
UE_API void UE::Online::FExternalUIEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547632)

<a id="sym-548193"></a>

## UE::Online::FExternalUIEOSGS::PreShutdown

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 46 · prototype

```
UE_API void UE::Online::FExternalUIEOSGS::PreShutdown()
```

[Разбор связанной реализации](symbols-0548.md#sym-547633)

<a id="sym-548194"></a>

## UE::Online::FExternalUIEOSGS::RegisterEventHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 49 · prototype

```
UE_API void UE::Online::FExternalUIEOSGS::RegisterEventHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547634)

<a id="sym-548195"></a>

## UE::Online::FExternalUIEOSGS::UnregisterEventHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 50 · prototype

```
UE_API void UE::Online::FExternalUIEOSGS::UnregisterEventHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547635)

<a id="sym-548196"></a>

## UE::Online::FExternalUIEOSGS::HandleDisplaySettingsUpdated

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 52 · prototype

```
UE_API void UE::Online::FExternalUIEOSGS::HandleDisplaySettingsUpdated(const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547636)

<a id="sym-548197"></a>

## UE::Online::FExternalUIEOSGS::ProcessDisplaySettingsUpdatedImplOp

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/ExternalUIEOSGS.h, строка 54 · prototype

```
UE_API TOnlineAsyncOpHandle<FExternalUIProcessDisplaySettingsUpdatedImp> UE::Online::FExternalUIEOSGS::ProcessDisplaySettingsUpdatedImplOp(FExternalUIProcessDisplaySettingsUpdatedImp::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547637)

<a id="sym-548198"></a>

## UE::Online::FLeaderboardsEOSGS::FLeaderboardsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LeaderboardsEOSGS.h, строка 21 · prototype

```
UE::Online::FLeaderboardsEOSGS::FLeaderboardsEOSGS(FOnlineServicesEpicCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0548.md#sym-547646)

<a id="sym-548199"></a>

## UE::Online::FLeaderboardsEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LeaderboardsEOSGS.h, строка 24 · prototype

```
void UE::Online::FLeaderboardsEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547647)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-548200"></a>

## UE::Online::FLeaderboardsEOSGS::ReadEntriesForUsers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LeaderboardsEOSGS.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::FLeaderboardsEOSGS::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547648)

Комментарий исходника

```
ILeaderboards
```

<a id="sym-548201"></a>

## UE::Online::FLeaderboardsEOSGS::ReadEntriesAroundRank

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LeaderboardsEOSGS.h, строка 28 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::FLeaderboardsEOSGS::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547654)

<a id="sym-548202"></a>

## UE::Online::FLeaderboardsEOSGS::ReadEntriesAroundUser

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LeaderboardsEOSGS.h, строка 29 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::FLeaderboardsEOSGS::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547658)

<a id="sym-548203"></a>

## UE::Online::FLeaderboardsEOSGS::ReadEntriesInRange

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LeaderboardsEOSGS.h, строка 32 · prototype

```
void UE::Online::FLeaderboardsEOSGS::ReadEntriesInRange(uint32 StartIndex,uint32 EndIndex,TArray<FLeaderboardEntry> & OutEntries)
```

[Разбор связанной реализации](symbols-0548.md#sym-547653)

<a id="sym-548204"></a>

## UE::Online::FLobbiesEOSGS::FLobbiesEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 191 · prototype

```
UE::Online::FLobbiesEOSGS::FLobbiesEOSGS(FOnlineServicesEpicCommon & InServices)
```

[Разбор связанной реализации](symbols-0548.md#sym-547662)

<a id="sym-548205"></a>

## UE::Online::FLobbiesEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 193 · prototype

```
void UE::Online::FLobbiesEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547663)

<a id="sym-548206"></a>

## UE::Online::FLobbiesEOSGS::PreShutdown

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 194 · prototype

```
void UE::Online::FLobbiesEOSGS::PreShutdown()
```

[Разбор связанной реализации](symbols-0548.md#sym-547664)

<a id="sym-548207"></a>

## UE::Online::FLobbiesEOSGS::CreateLobby

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 196 · prototype

```
TOnlineAsyncOpHandle<FCreateLobby> UE::Online::FLobbiesEOSGS::CreateLobby(FCreateLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547665)

<a id="sym-548208"></a>

## UE::Online::FLobbiesEOSGS::FindLobbies

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 197 · prototype

```
TOnlineAsyncOpHandle<FFindLobbies> UE::Online::FLobbiesEOSGS::FindLobbies(FFindLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547676)

<a id="sym-548209"></a>

## UE::Online::FLobbiesEOSGS::JoinLobby

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 198 · prototype

```
TOnlineAsyncOpHandle<FJoinLobby> UE::Online::FLobbiesEOSGS::JoinLobby(FJoinLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547680)

<a id="sym-548210"></a>

## UE::Online::FLobbiesEOSGS::LeaveLobby

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 199 · prototype

```
TOnlineAsyncOpHandle<FLeaveLobby> UE::Online::FLobbiesEOSGS::LeaveLobby(FLeaveLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547691)

<a id="sym-548211"></a>

## UE::Online::FLobbiesEOSGS::InviteLobbyMember

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 200 · prototype

```
TOnlineAsyncOpHandle<FInviteLobbyMember> UE::Online::FLobbiesEOSGS::InviteLobbyMember(FInviteLobbyMember::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547695)

<a id="sym-548212"></a>

## UE::Online::FLobbiesEOSGS::DeclineLobbyInvitation

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 201 · prototype

```
TOnlineAsyncOpHandle<FDeclineLobbyInvitation> UE::Online::FLobbiesEOSGS::DeclineLobbyInvitation(FDeclineLobbyInvitation::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547699)

<a id="sym-548213"></a>

## UE::Online::FLobbiesEOSGS::KickLobbyMember

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 202 · prototype

```
TOnlineAsyncOpHandle<FKickLobbyMember> UE::Online::FLobbiesEOSGS::KickLobbyMember(FKickLobbyMember::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547703)

<a id="sym-548214"></a>

## UE::Online::FLobbiesEOSGS::PromoteLobbyMember

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 203 · prototype

```
TOnlineAsyncOpHandle<FPromoteLobbyMember> UE::Online::FLobbiesEOSGS::PromoteLobbyMember(FPromoteLobbyMember::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547707)

<a id="sym-548215"></a>

## UE::Online::FLobbiesEOSGS::ModifyLobbyJoinPolicy

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 204 · prototype

```
TOnlineAsyncOpHandle<FModifyLobbyJoinPolicy> UE::Online::FLobbiesEOSGS::ModifyLobbyJoinPolicy(FModifyLobbyJoinPolicy::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547711)

<a id="sym-548216"></a>

## UE::Online::FLobbiesEOSGS::ModifyLobbyAttributes

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 205 · prototype

```
TOnlineAsyncOpHandle<FModifyLobbyAttributes> UE::Online::FLobbiesEOSGS::ModifyLobbyAttributes(FModifyLobbyAttributes::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547715)

<a id="sym-548217"></a>

## UE::Online::FLobbiesEOSGS::ModifyLobbyMemberAttributes

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 206 · prototype

```
TOnlineAsyncOpHandle<FModifyLobbyMemberAttributes> UE::Online::FLobbiesEOSGS::ModifyLobbyMemberAttributes(FModifyLobbyMemberAttributes::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547719)

<a id="sym-548218"></a>

## UE::Online::FLobbiesEOSGS::GetJoinedLobbies

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 207 · prototype

```
TOnlineResult<FGetJoinedLobbies> UE::Online::FLobbiesEOSGS::GetJoinedLobbies(FGetJoinedLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547723)

<a id="sym-548219"></a>

## UE::Online::FLobbiesEOSGS::HandleLobbyUpdated

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 210 · prototype

```
void UE::Online::FLobbiesEOSGS::HandleLobbyUpdated(const EOS_Lobby_LobbyUpdateReceivedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547724)

<a id="sym-548220"></a>

## UE::Online::FLobbiesEOSGS::HandleLobbyMemberUpdated

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 211 · prototype

```
void UE::Online::FLobbiesEOSGS::HandleLobbyMemberUpdated(const EOS_Lobby_LobbyMemberUpdateReceivedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547726)

<a id="sym-548221"></a>

## UE::Online::FLobbiesEOSGS::HandleLobbyMemberStatusReceived

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 212 · prototype

```
void UE::Online::FLobbiesEOSGS::HandleLobbyMemberStatusReceived(const EOS_Lobby_LobbyMemberStatusReceivedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547728)

<a id="sym-548222"></a>

## UE::Online::FLobbiesEOSGS::HandleLobbyInviteReceived

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 213 · prototype

```
void UE::Online::FLobbiesEOSGS::HandleLobbyInviteReceived(const EOS_Lobby_LobbyInviteReceivedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547730)

<a id="sym-548223"></a>

## UE::Online::FLobbiesEOSGS::HandleLobbyInviteAccepted

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 214 · prototype

```
void UE::Online::FLobbiesEOSGS::HandleLobbyInviteAccepted(const EOS_Lobby_LobbyInviteAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547732)

<a id="sym-548224"></a>

## UE::Online::FLobbiesEOSGS::HandleJoinLobbyAccepted

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 215 · prototype

```
void UE::Online::FLobbiesEOSGS::HandleJoinLobbyAccepted(const EOS_Lobby_JoinLobbyAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547734)

<a id="sym-548225"></a>

## UE::Online::FLobbiesEOSGS::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 217 · prototype

```
FAccountId UE::Online::FLobbiesEOSGS::FindAccountId(const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547778)

<a id="sym-548226"></a>

## UE::Online::FLobbiesEOSGS::CheckMetadata

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 221 · prototype

```
void UE::Online::FLobbiesEOSGS::CheckMetadata()
```

[Разбор связанной реализации](symbols-0548.md#sym-547736)

<a id="sym-548227"></a>

## UE::Online::FLobbiesEOSGS::RegisterHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 224 · prototype

```
void UE::Online::FLobbiesEOSGS::RegisterHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547753)

<a id="sym-548228"></a>

## UE::Online::FLobbiesEOSGS::UnregisterHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 225 · prototype

```
void UE::Online::FLobbiesEOSGS::UnregisterHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547754)

<a id="sym-548229"></a>

## UE::Online::FLobbiesEOSGS::AddActiveLobby

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 227 · prototype

```
void UE::Online::FLobbiesEOSGS::AddActiveLobby(FAccountId LocalAccountId,bool bPresenceEnabled,const TSharedRef<FLobbyDataEOS> & LobbyData)
```

[Разбор связанной реализации](symbols-0548.md#sym-547755)

<a id="sym-548230"></a>

## UE::Online::FLobbiesEOSGS::RemoveActiveLobby

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 228 · prototype

```
void UE::Online::FLobbiesEOSGS::RemoveActiveLobby(FAccountId LocalAccountId,const TSharedRef<FLobbyDataEOS> & LobbyData)
```

[Разбор связанной реализации](symbols-0548.md#sym-547756)

<a id="sym-548231"></a>

## UE::Online::FLobbiesEOSGS::AddActiveInvite

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 231 · prototype

```
void UE::Online::FLobbiesEOSGS::AddActiveInvite(const TSharedRef<FLobbyInviteDataEOS> & Invite)
```

[Разбор связанной реализации](symbols-0548.md#sym-547757)

Комментарий исходника

```
Todo: store list of invites per lobby.
```

<a id="sym-548232"></a>

## UE::Online::FLobbiesEOSGS::RemoveActiveInvite

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 232 · prototype

```
void UE::Online::FLobbiesEOSGS::RemoveActiveInvite(const TSharedRef<FLobbyInviteDataEOS> & Invite)
```

[Разбор связанной реализации](symbols-0548.md#sym-547758)

<a id="sym-548233"></a>

## UE::Online::FLobbiesEOSGS::GetActiveInvite

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 233 · prototype

```
TSharedPtr<FLobbyInviteDataEOS> UE::Online::FLobbiesEOSGS::GetActiveInvite(FAccountId TargetUser,FLobbyId TargetLobbyId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547759)

<a id="sym-548234"></a>

## UE::Online::FLobbiesEOSGS::LeaveLobbyImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 236 · prototype

```
TFuture<TDefaultErrorResult<FLobbiesLeaveLobbyImpl>> UE::Online::FLobbiesEOSGS::LeaveLobbyImpl(FLobbiesLeaveLobbyImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547760)

Комментарий исходника

```
LobbyData will be fetched from the operation data if not set in Params.
```

<a id="sym-548235"></a>

## UE::Online::FLobbiesEOSGS::DestroyLobbyImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 237 · prototype

```
TFuture<TDefaultErrorResult<FLobbiesDestroyLobbyImpl>> UE::Online::FLobbiesEOSGS::DestroyLobbyImpl(FLobbiesDestroyLobbyImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547762)

<a id="sym-548236"></a>

## UE::Online::FLobbiesEOSGS::InviteLobbyMemberImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 238 · prototype

```
TFuture<TDefaultErrorResult<FLobbiesInviteLobbyMemberImpl>> UE::Online::FLobbiesEOSGS::InviteLobbyMemberImpl(FLobbiesInviteLobbyMemberImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547764)

<a id="sym-548237"></a>

## UE::Online::FLobbiesEOSGS::DeclineLobbyInvitationImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 239 · prototype

```
TFuture<TDefaultErrorResult<FLobbiesDeclineLobbyInvitationImpl>> UE::Online::FLobbiesEOSGS::DeclineLobbyInvitationImpl(FLobbiesDeclineLobbyInvitationImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547766)

<a id="sym-548238"></a>

## UE::Online::FLobbiesEOSGS::KickLobbyMemberImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 240 · prototype

```
TFuture<TDefaultErrorResult<FLobbiesKickLobbyMemberImpl>> UE::Online::FLobbiesEOSGS::KickLobbyMemberImpl(FLobbiesKickLobbyMemberImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547768)

<a id="sym-548239"></a>

## UE::Online::FLobbiesEOSGS::PromoteLobbyMemberImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 241 · prototype

```
TFuture<TDefaultErrorResult<FLobbiesPromoteLobbyMemberImpl>> UE::Online::FLobbiesEOSGS::PromoteLobbyMemberImpl(FLobbiesPromoteLobbyMemberImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547770)

<a id="sym-548240"></a>

## UE::Online::FLobbiesEOSGS::ModifyLobbyDataImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 242 · prototype

```
TFuture<TDefaultErrorResult<FLobbiesModifyLobbyDataImpl>> UE::Online::FLobbiesEOSGS::ModifyLobbyDataImpl(FLobbiesModifyLobbyDataImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547772)

<a id="sym-548241"></a>

## UE::Online::FLobbiesEOSGS::ProcessLobbyNotificationImplOp

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/LobbiesEOSGS.h, строка 243 · prototype

```
TOnlineAsyncOpHandle<FLobbiesProcessLobbyNotificationImpl> UE::Online::FLobbiesEOSGS::ProcessLobbyNotificationImplOp(FLobbiesProcessLobbyNotificationImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547774)

<a id="sym-548242"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 23 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer(FNboSerializeToBuffer & Ar,const EOnlineServices ServicesType)
```

AST · строки 23–26

```
25 Операция — Ar << (__underlying_type(EOnlineServices))ServicesType
```

<a id="sym-548243"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 28 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer(FNboSerializeToBuffer & Ar,const FAccountId & UniqueId)
```

AST · строки 28–36

```
30 Объявляет — const TArray<uint8> Data = FOnlineAccountIdRegistryEOSGS::GetRegistered(UniqueId.GetOnlineServicesType()).ToReplicationData(UniqueId);
32 Вызывает SerializeToBuffer(Ar, UniqueId.GetOnlineServicesType())
34 Операция — Ar << Data.Num()
35 Вызывает Ar.WriteBinary(Data.GetData(), Data.Num())
```

<a id="sym-548244"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 38 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer(FNboSerializeToBuffer & Ar,const FOnlineSessionId & SessionId)
```

AST · строки 38–46

```
40 Объявляет — const TArray<uint8> Data = FOnlineSessionIdRegistryEOSGS::GetRegistered(SessionId.GetOnlineServicesType()).ToReplicationData(SessionId);
42 Вызывает SerializeToBuffer(Ar, SessionId.GetOnlineServicesType())
44 Операция — Ar << Data.Num()
45 Вызывает Ar.WriteBinary(Data.GetData(), Data.Num())
```

<a id="sym-548245"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 48 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionMemberIdsSet & SessionMembersSet)
```

AST · строки 48–56

```
50 Операция — Packet << SessionMembersSet.Num()
52 Перебор — for (const FAccountId& SessionMember : SessionMembersSet)
54   Вызывает SerializeToBuffer(Packet, SessionMember)
```

<a id="sym-548246"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 60 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Ar,EOnlineServices & ServicesType)
```

AST · строки 60–67

```
62 Операция — using UnderlyingType = __underlying_type(EOnlineServices);
63 Объявляет — UnderlyingType Value;
64 Операция — Ar >> Value
66 Записывает в ServicesType значение (EOnlineServices)Value
```

<a id="sym-548247"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 69 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Ar,FAccountId & UniqueId)
```

AST · строки 69–81

```
71 Объявляет — EOnlineServices ServicesType;
72 Вызывает SerializeFromBuffer(Ar, ServicesType)
74 Объявляет — int32 Size;
75 Операция — Ar >> Size
77 Объявляет — TArray<uint8> Data;
78 Вызывает Ar.ReadBinaryArray(Data, Size)
80 Записывает в UniqueId значение FOnlineAccountIdRegistryEOSGS::GetRegistered(ServicesType).FromReplicationData(Data)
```

<a id="sym-548248"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 83 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Ar,FOnlineSessionId & SessionId)
```

AST · строки 83–95

```
85 Объявляет — EOnlineServices ServicesType;
86 Вызывает SerializeFromBuffer(Ar, ServicesType)
88 Объявляет — int32 Size;
89 Операция — Ar >> Size
91 Объявляет — TArray<uint8> Data;
92 Вызывает Ar.ReadBinaryArray(Data, Size)
94 Записывает в SessionId значение FOnlineSessionIdRegistryEOSGS::GetRegistered(ServicesType).FromReplicationData(Data)
```

<a id="sym-548249"></a>

## UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/NboSerializerEOSGSSvc.h, строка 97 · function

```
void UE::Online::NboSerializerEOSGSSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionMemberIdsSet & SessionMembersSet)
```

AST · строки 97–109

```
99 Объявляет — int32 NumEntries = 0;
100 Операция — Packet >> NumEntries
102 Цикл — for (int32 Index = 0; Index < NumEntries; ++Index)
104   Объявляет — FAccountId Key;
105   Вызывает SerializeFromBuffer(Packet, Key)
107   Вызывает SessionMembersSet.Emplace(Key)
```

<a id="sym-548250"></a>

## UE::Online::IOnlineAccountIdRegistryEOSGS::FindOrAddAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 18 · prototype

```
FAccountId UE::Online::IOnlineAccountIdRegistryEOSGS::FindOrAddAccountId(const EOS_ProductUserId ProductUserId)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548251"></a>

## UE::Online::IOnlineAccountIdRegistryEOSGS::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 19 · prototype

```
FAccountId UE::Online::IOnlineAccountIdRegistryEOSGS::FindAccountId(EOS_ProductUserId ProductUserId) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548252"></a>

## UE::Online::IOnlineAccountIdRegistryEOSGS::GetProductUserId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 20 · prototype

```
EOS_ProductUserId UE::Online::IOnlineAccountIdRegistryEOSGS::GetProductUserId(const FAccountId & AccountId) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548253"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::FOnlineAccountIdRegistryEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 31 · prototype

```
UE::Online::FOnlineAccountIdRegistryEOSGS::FOnlineAccountIdRegistryEOSGS()
```

[Разбор связанной реализации](symbols-0548.md#sym-547920)

<a id="sym-548254"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::FOnlineAccountIdRegistryEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 32 · prototype

```
UE::Online::FOnlineAccountIdRegistryEOSGS::FOnlineAccountIdRegistryEOSGS(EOnlineServices Services)
```

[Разбор связанной реализации](symbols-0548.md#sym-547921)

<a id="sym-548255"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::~FOnlineAccountIdRegistryEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 34 · prototype

```
UE::Online::FOnlineAccountIdRegistryEOSGS::~FOnlineAccountIdRegistryEOSGS()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548256"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::FindOrAddAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 37 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryEOSGS::FindOrAddAccountId(const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547922)

Комментарий исходника

```
Begin IOnlineAccountIdRegistryEOSGS
```

<a id="sym-548257"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 38 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryEOSGS::FindAccountId(const EOS_ProductUserId ProductUserId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547923)

<a id="sym-548258"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::GetProductUserId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 39 · prototype

```
EOS_ProductUserId UE::Online::FOnlineAccountIdRegistryEOSGS::GetProductUserId(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547924)

<a id="sym-548259"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::ToString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 43 · prototype

```
FString UE::Online::FOnlineAccountIdRegistryEOSGS::ToString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547925)

Комментарий исходника

```
Begin IOnlineAccountIdRegistry
```

<a id="sym-548260"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::ToLogString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 44 · prototype

```
FString UE::Online::FOnlineAccountIdRegistryEOSGS::ToLogString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547926)

<a id="sym-548261"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::ToReplicationData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 45 · prototype

```
TArray<uint8> UE::Online::FOnlineAccountIdRegistryEOSGS::ToReplicationData(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547927)

<a id="sym-548262"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::FromReplicationData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 46 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryEOSGS::FromReplicationData(const TArray<uint8> & ReplicationData)
```

[Разбор связанной реализации](symbols-0548.md#sym-547928)

<a id="sym-548263"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::FromStringData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 47 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryEOSGS::FromStringData(const FString & StringData)
```

[Разбор связанной реализации](symbols-0548.md#sym-547929)

<a id="sym-548264"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::GetRegistered

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 51 · prototype

```
IOnlineAccountIdRegistryEOSGS & UE::Online::FOnlineAccountIdRegistryEOSGS::GetRegistered()
```

[Разбор связанной реализации](symbols-0548.md#sym-547930)

<a id="sym-548265"></a>

## UE::Online::FOnlineAccountIdRegistryEOSGS::GetRegistered

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 53 · prototype

```
IOnlineAccountIdRegistryEOSGS & UE::Online::FOnlineAccountIdRegistryEOSGS::GetRegistered(EOnlineServices Services)
```

[Разбор связанной реализации](symbols-0548.md#sym-547931)

<a id="sym-548266"></a>

## UE::Online::GetProductUserId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 59 · prototype

```
EOS_ProductUserId UE::Online::GetProductUserId(const FAccountId & AccountId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547932)

<a id="sym-548267"></a>

## UE::Online::GetProductUserIdChecked

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 60 · prototype

```
EOS_ProductUserId UE::Online::GetProductUserIdChecked(const FAccountId & AccountId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547933)

<a id="sym-548268"></a>

## UE::Online::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 63 · prototype

```
FAccountId UE::Online::FindAccountId(const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547934)

<a id="sym-548269"></a>

## UE::Online::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 64 · prototype

```
FAccountId UE::Online::FindAccountId(EOnlineServices Services,const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547935)

<a id="sym-548270"></a>

## UE::Online::FindAccountIdChecked

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 67 · prototype

```
FAccountId UE::Online::FindAccountIdChecked(const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547936)

<a id="sym-548271"></a>

## UE::Online::FindAccountIdChecked

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 68 · prototype

```
FAccountId UE::Online::FindAccountIdChecked(EOnlineServices Services,const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0548.md#sym-547937)

<a id="sym-548272"></a>

## UE::Online::ValidateOnlineId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineIdEOSGS.h, строка 72 · function

```
bool UE::Online::ValidateOnlineId(const TOnlineId<IdType> OnlineId)
```

AST · строки 72–75

```
74 Возвращает OnlineId.IsValid() && (OnlineId.GetOnlineServicesType() == EOnlineServices::Epic)
```

<a id="sym-548273"></a>

## UE::Online::FOnlineServicesEOSGS::FOnlineServicesEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 28 · prototype

```
UE::Online::FOnlineServicesEOSGS::FOnlineServicesEOSGS(FName InstanceName,FName InstanceConfigName)
```

[Разбор связанной реализации](symbols-0548.md#sym-547938)

<a id="sym-548274"></a>

## UE::Online::FOnlineServicesEOSGS::~FOnlineServicesEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 29 · prototype

```
UE::Online::FOnlineServicesEOSGS::~FOnlineServicesEOSGS()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548275"></a>

## UE::Online::FOnlineServicesEOSGS::PreInit

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 31 · prototype

```
bool UE::Online::FOnlineServicesEOSGS::PreInit()
```

[Разбор связанной реализации](symbols-0548.md#sym-547939)

<a id="sym-548276"></a>

## UE::Online::FOnlineServicesEOSGS::Destroy

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 32 · prototype

```
void UE::Online::FOnlineServicesEOSGS::Destroy()
```

[Разбор связанной реализации](symbols-0548.md#sym-547940)

<a id="sym-548277"></a>

## UE::Online::FOnlineServicesEOSGS::RegisterComponents

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 33 · prototype

```
void UE::Online::FOnlineServicesEOSGS::RegisterComponents()
```

[Разбор связанной реализации](symbols-0548.md#sym-547941)

<a id="sym-548278"></a>

## UE::Online::FOnlineServicesEOSGS::GetResolvedConnectString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 34 · prototype

```
TOnlineResult<FGetResolvedConnectString> UE::Online::FOnlineServicesEOSGS::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547942)

<a id="sym-548279"></a>

## UE::Online::FOnlineServicesEOSGS::GetServicesProvider

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 35 · function

```
EOnlineServices UE::Online::FOnlineServicesEOSGS::GetServicesProvider() const
```

AST · строки 35–35

```
35 Возвращает EOnlineServices::Epic
```

<a id="sym-548280"></a>

## UE::Online::FOnlineServicesEOSGS::GetPlayerReportsInterface

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 37 · prototype

```
IPlayerReportsPtr UE::Online::FOnlineServicesEOSGS::GetPlayerReportsInterface()
```

[Разбор связанной реализации](symbols-0548.md#sym-547943)

<a id="sym-548281"></a>

## UE::Online::FOnlineServicesEOSGS::GetPlayerSanctionsInterface

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 38 · prototype

```
IPlayerSanctionsPtr UE::Online::FOnlineServicesEOSGS::GetPlayerSanctionsInterface()
```

[Разбор связанной реализации](symbols-0548.md#sym-547944)

<a id="sym-548282"></a>

## UE::Online::FOnlineServicesEOSGS::GetServiceConfigNameStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGS.h, строка 40 · function

```
const TCHAR * UE::Online::FOnlineServicesEOSGS::GetServiceConfigNameStatic()
```

Возвращает результат TEXT с аргументами "EOS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("EOS")
```

<a id="sym-548283"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSInterfaces/PlayerReports.h, строка 25 · prototype

```
const TCHAR * UE::Online::LexToString(EPlayerReportCategory Value)
```

[Разбор связанной реализации](symbols-0548.md#sym-547945)

<a id="sym-548284"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSInterfaces/PlayerReports.h, строка 26 · prototype

```
void UE::Online::LexFromString(EPlayerReportCategory & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0548.md#sym-547946)

<a id="sym-548285"></a>

## UE::Online::IPlayerReports::SendPlayerReport

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSInterfaces/PlayerReports.h, строка 60 · prototype

```
TOnlineAsyncOpHandle<FSendPlayerReport> UE::Online::IPlayerReports::SendPlayerReport(FSendPlayerReport::Params && Params)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548286"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSInterfaces/PlayerSanctions.h, строка 22 · prototype

```
const TCHAR * UE::Online::LexToString(EPlayerSanctionAppealReason Value)
```

[Разбор связанной реализации](symbols-0548.md#sym-547947)

<a id="sym-548287"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSInterfaces/PlayerSanctions.h, строка 23 · prototype

```
void UE::Online::LexFromString(EPlayerSanctionAppealReason & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0548.md#sym-547948)

<a id="sym-548288"></a>

## UE::Online::IPlayerSanctions::CreatePlayerSanctionAppeal

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSInterfaces/PlayerSanctions.h, строка 84 · prototype

```
TOnlineAsyncOpHandle<FCreatePlayerSanctionAppeal> UE::Online::IPlayerSanctions::CreatePlayerSanctionAppeal(FCreatePlayerSanctionAppeal::Params && Params)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548289"></a>

## UE::Online::IPlayerSanctions::ReadEntriesForUser

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSInterfaces/PlayerSanctions.h, строка 89 · prototype

```
TOnlineAsyncOpHandle<FReadActivePlayerSanctions> UE::Online::IPlayerSanctions::ReadEntriesForUser(FReadActivePlayerSanctions::Params && Params)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548290"></a>

## UE::Online::FOnlineServicesEOSGSModule::GetRegistryPriority

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSModule.h, строка 12 · prototype

```
int UE::Online::FOnlineServicesEOSGSModule::GetRegistryPriority()
```

[Разбор связанной реализации](symbols-0548.md#sym-547951)

<a id="sym-548291"></a>

## UE::Online::FOnlineServicesEOSGSModule::StartupModule

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSModule.h, строка 16 · prototype

```
void UE::Online::FOnlineServicesEOSGSModule::StartupModule()
```

[Разбор связанной реализации](symbols-0548.md#sym-547952)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-548292"></a>

## UE::Online::FOnlineServicesEOSGSModule::ShutdownModule

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/OnlineServicesEOSGSModule.h, строка 17 · prototype

```
void UE::Online::FOnlineServicesEOSGSModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0548.md#sym-547953)

<a id="sym-548293"></a>

## UE::Online::FPlayerReportsEOSGS::FPlayerReportsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerReportsEOSGS.h, строка 27 · prototype

```
UE::Online::FPlayerReportsEOSGS::FPlayerReportsEOSGS(FOnlineServicesEOSGS & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0548.md#sym-547955)

<a id="sym-548294"></a>

## UE::Online::FPlayerReportsEOSGS::~FPlayerReportsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerReportsEOSGS.h, строка 28 · prototype

```
UE::Online::FPlayerReportsEOSGS::~FPlayerReportsEOSGS()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548295"></a>

## UE::Online::FPlayerReportsEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerReportsEOSGS.h, строка 31 · prototype

```
void UE::Online::FPlayerReportsEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547956)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548296"></a>

## UE::Online::FPlayerReportsEOSGS::RegisterCommands

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerReportsEOSGS.h, строка 32 · prototype

```
void UE::Online::FPlayerReportsEOSGS::RegisterCommands()
```

[Разбор связанной реализации](symbols-0548.md#sym-547957)

<a id="sym-548297"></a>

## UE::Online::FPlayerReportsEOSGS::SendPlayerReport

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerReportsEOSGS.h, строка 35 · prototype

```
TOnlineAsyncOpHandle<FSendPlayerReport> UE::Online::FPlayerReportsEOSGS::SendPlayerReport(FSendPlayerReport::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547959)

Комментарий исходника

```
IPlayerReports
```

<a id="sym-548298"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerReportsEOSGS.h, строка 41 · prototype

```
FString UE::Online::ToLogString(const FSendPlayerReport::Result & PlayerReports)
```

[Разбор связанной реализации](symbols-0548.md#sym-547963)

<a id="sym-548299"></a>

## UE::Online::FPlayerSanctionsEOSGS::FPlayerSanctionsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 25 · prototype

```
UE::Online::FPlayerSanctionsEOSGS::FPlayerSanctionsEOSGS(FOnlineServicesEOSGS & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0548.md#sym-547964)

<a id="sym-548300"></a>

## UE::Online::FPlayerSanctionsEOSGS::~FPlayerSanctionsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 26 · prototype

```
UE::Online::FPlayerSanctionsEOSGS::~FPlayerSanctionsEOSGS()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548301"></a>

## UE::Online::FPlayerSanctionsEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 29 · prototype

```
void UE::Online::FPlayerSanctionsEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547965)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548302"></a>

## UE::Online::FPlayerSanctionsEOSGS::RegisterCommands

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 30 · prototype

```
void UE::Online::FPlayerSanctionsEOSGS::RegisterCommands()
```

[Разбор связанной реализации](symbols-0548.md#sym-547966)

<a id="sym-548303"></a>

## UE::Online::FPlayerSanctionsEOSGS::CreatePlayerSanctionAppeal

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 33 · prototype

```
TOnlineAsyncOpHandle<FCreatePlayerSanctionAppeal> UE::Online::FPlayerSanctionsEOSGS::CreatePlayerSanctionAppeal(FCreatePlayerSanctionAppeal::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547968)

Комментарий исходника

```
IPlayerSanctions
```

<a id="sym-548304"></a>

## UE::Online::FPlayerSanctionsEOSGS::ReadEntriesForUser

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 34 · prototype

```
TOnlineAsyncOpHandle<FReadActivePlayerSanctions> UE::Online::FPlayerSanctionsEOSGS::ReadEntriesForUser(FReadActivePlayerSanctions::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547972)

<a id="sym-548305"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 40 · prototype

```
FString UE::Online::ToLogString(const FReadActivePlayerSanctions::Result & ReadPlayerSanctionResult)
```

[Разбор связанной реализации](symbols-0548.md#sym-547977)

<a id="sym-548306"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/PlayerSanctionsEOSGS.h, строка 41 · prototype

```
FString UE::Online::ToLogString(const FReadActivePlayerSanctions::Result & ReadPlayerSanctionResult)
```

[Разбор связанной реализации](symbols-0548.md#sym-547977)

<a id="sym-548307"></a>

## UE::Online::FOnlineSessionIdRegistryEOSGS::Get

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 24 · function

```
FOnlineSessionIdRegistryEOSGS & UE::Online::FOnlineSessionIdRegistryEOSGS::Get()
```

Возвращает результат GetRegistered с аргументами EOnlineServices::Epic. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–24

```
24 Возвращает GetRegistered(EOnlineServices::Epic)
```

<a id="sym-548308"></a>

## UE::Online::FOnlineSessionIdRegistryEOSGS::GetRegistered

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 26 · prototype

```
FOnlineSessionIdRegistryEOSGS & UE::Online::FOnlineSessionIdRegistryEOSGS::GetRegistered(EOnlineServices Services)
```

[Разбор связанной реализации](symbols-0548.md#sym-547979)

<a id="sym-548309"></a>

## UE::Online::FOnlineSessionIdRegistryEOSGS::FOnlineSessionIdRegistryEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 31 · prototype

```
UE::Online::FOnlineSessionIdRegistryEOSGS::FOnlineSessionIdRegistryEOSGS(EOnlineServices ServicesType)
```

[Разбор связанной реализации](symbols-0548.md#sym-547978)

<a id="sym-548310"></a>

## UE::Online::FOnlineSessionInviteIdRegistryEOSGS::Get

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 38 · function

```
FOnlineSessionInviteIdRegistryEOSGS & UE::Online::FOnlineSessionInviteIdRegistryEOSGS::Get()
```

Возвращает результат GetRegistered с аргументами EOnlineServices::Epic. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–38

```
38 Возвращает GetRegistered(EOnlineServices::Epic)
```

<a id="sym-548311"></a>

## UE::Online::FOnlineSessionInviteIdRegistryEOSGS::GetRegistered

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 40 · prototype

```
FOnlineSessionInviteIdRegistryEOSGS & UE::Online::FOnlineSessionInviteIdRegistryEOSGS::GetRegistered(EOnlineServices Services)
```

[Разбор связанной реализации](symbols-0548.md#sym-547981)

<a id="sym-548312"></a>

## UE::Online::FOnlineSessionInviteIdRegistryEOSGS::FOnlineSessionInviteIdRegistryEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 45 · prototype

```
UE::Online::FOnlineSessionInviteIdRegistryEOSGS::FOnlineSessionInviteIdRegistryEOSGS(EOnlineServices ServicesType)
```

[Разбор связанной реализации](symbols-0548.md#sym-547980)

<a id="sym-548313"></a>

## UE::Online::FSessionModificationHandleEOSGS::FSessionModificationHandleEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 52 · function

```
UE::Online::FSessionModificationHandleEOSGS::FSessionModificationHandleEOSGS(EOS_HSessionModification InModificationHandle)
```

AST · строки 52–55

```
53 Инициализирует — : ModificationHandle(InModificationHandle)
54 Пустое тело функции.
```

<a id="sym-548314"></a>

## UE::Online::FSessionModificationHandleEOSGS::~FSessionModificationHandleEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 57 · function

```
UE::Online::FSessionModificationHandleEOSGS::~FSessionModificationHandleEOSGS()
```

Передаёт управление EOS_SessionModification_Release с аргументами ModificationHandle. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает EOS_SessionModification_Release(ModificationHandle)
```

<a id="sym-548315"></a>

## UE::Online::FSessionSearchHandleEOSGS::FSessionSearchHandleEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 67 · function

```
UE::Online::FSessionSearchHandleEOSGS::FSessionSearchHandleEOSGS(EOS_HSessionSearch InSearchHandle)
```

AST · строки 67–70

```
68 Инициализирует — : SearchHandle(InSearchHandle)
69 Пустое тело функции.
```

<a id="sym-548316"></a>

## UE::Online::FSessionSearchHandleEOSGS::~FSessionSearchHandleEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 72 · function

```
UE::Online::FSessionSearchHandleEOSGS::~FSessionSearchHandleEOSGS()
```

Передаёт управление EOS_SessionSearch_Release с аргументами SearchHandle. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает EOS_SessionSearch_Release(SearchHandle)
```

<a id="sym-548317"></a>

## UE::Online::FSessionDetailsHandleEOSGS::FSessionDetailsHandleEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 82 · function

```
UE::Online::FSessionDetailsHandleEOSGS::FSessionDetailsHandleEOSGS(EOS_HSessionDetails InSessionDetailsHandle)
```

AST · строки 82–85

```
83 Инициализирует — : SessionDetailsHandle(InSessionDetailsHandle)
84 Пустое тело функции.
```

<a id="sym-548318"></a>

## UE::Online::FSessionDetailsHandleEOSGS::~FSessionDetailsHandleEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 87 · function

```
UE::Online::FSessionDetailsHandleEOSGS::~FSessionDetailsHandleEOSGS()
```

Передаёт управление EOS_SessionDetails_Release с аргументами SessionDetailsHandle. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает EOS_SessionDetails_Release(SessionDetailsHandle)
```

<a id="sym-548319"></a>

## UE::Online::FSessionEOSGS::FSessionEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 96 · prototype

```
UE::Online::FSessionEOSGS::FSessionEOSGS()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548320"></a>

## UE::Online::FSessionEOSGS::FSessionEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 97 · prototype

```
UE::Online::FSessionEOSGS::FSessionEOSGS(const FSessionEOSGS & InSession)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548321"></a>

## UE::Online::FSessionEOSGS::FSessionEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 100 · prototype

```
UE::Online::FSessionEOSGS::FSessionEOSGS(const FSessionsEOSGS & SessionsInstance,const TSharedPtr<FSessionDetailsHandleEOSGS> & InSessionDetailsHandle)
```

[Разбор связанной реализации](symbols-0548.md#sym-547982)

Комментарий исходника

```
This constructor should only be used by BuildSessionFromDetailsHandle, after all user ids in the session have been resolved.
```

<a id="sym-548322"></a>

## UE::Online::FSessionEOSGS::Cast

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 102 · prototype

```
const FSessionEOSGS & UE::Online::FSessionEOSGS::Cast(const ISession & InSession)
```

[Разбор связанной реализации](symbols-0548.md#sym-547983)

<a id="sym-548323"></a>

## UE::Online::FSessionsEOSGS::FSessionsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 197 · prototype

```
UE::Online::FSessionsEOSGS::FSessionsEOSGS(FOnlineServicesEpicCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0548.md#sym-547984)

<a id="sym-548324"></a>

## UE::Online::FSessionsEOSGS::~FSessionsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 198 · prototype

```
UE::Online::FSessionsEOSGS::~FSessionsEOSGS()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548325"></a>

## UE::Online::FSessionsEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 201 · prototype

```
void UE::Online::FSessionsEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0548.md#sym-547985)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-548326"></a>

## UE::Online::FSessionsEOSGS::Shutdown

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 202 · prototype

```
void UE::Online::FSessionsEOSGS::Shutdown()
```

[Разбор связанной реализации](symbols-0548.md#sym-547986)

<a id="sym-548327"></a>

## UE::Online::FSessionsEOSGS::SetPresenceSession

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 205 · prototype

```
TOnlineResult<FSetPresenceSession> UE::Online::FSessionsEOSGS::SetPresenceSession(FSetPresenceSession::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547995)

Комментарий исходника

```
FSessionsCommon
```

<a id="sym-548328"></a>

## UE::Online::FSessionsEOSGS::ClearPresenceSession

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 206 · prototype

```
TOnlineResult<FClearPresenceSession> UE::Online::FSessionsEOSGS::ClearPresenceSession(FClearPresenceSession::Params && Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547996)

<a id="sym-548329"></a>

## UE::Online::FSessionsEOSGS::CreateSessionImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 207 · prototype

```
TFuture<TOnlineResult<FCreateSession>> UE::Online::FSessionsEOSGS::CreateSessionImpl(const FCreateSession::Params & Params)
```

[Разбор связанной реализации](symbols-0548.md#sym-547997)

<a id="sym-548330"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionSettingsImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 208 · prototype

```
TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsEOSGS::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548010)

<a id="sym-548331"></a>

## UE::Online::FSessionsEOSGS::LeaveSessionImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 209 · prototype

```
TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsEOSGS::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548020)

<a id="sym-548332"></a>

## UE::Online::FSessionsEOSGS::FindSessionsImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 210 · prototype

```
TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsEOSGS::FindSessionsImpl(const FFindSessions::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548029)

<a id="sym-548333"></a>

## UE::Online::FSessionsEOSGS::JoinSessionImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 211 · prototype

```
TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsEOSGS::JoinSessionImpl(const FJoinSession::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548033)

<a id="sym-548334"></a>

## UE::Online::FSessionsEOSGS::AddSessionMemberImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 212 · prototype

```
TFuture<TOnlineResult<FAddSessionMember>> UE::Online::FSessionsEOSGS::AddSessionMemberImpl(const FAddSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548046)

<a id="sym-548335"></a>

## UE::Online::FSessionsEOSGS::RemoveSessionMemberImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 213 · prototype

```
TFuture<TOnlineResult<FRemoveSessionMember>> UE::Online::FSessionsEOSGS::RemoveSessionMemberImpl(const FRemoveSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548048)

<a id="sym-548336"></a>

## UE::Online::FSessionsEOSGS::SendSessionInviteImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 214 · prototype

```
TFuture<TOnlineResult<FSendSessionInvite>> UE::Online::FSessionsEOSGS::SendSessionInviteImpl(const FSendSessionInvite::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548041)

<a id="sym-548337"></a>

## UE::Online::FSessionsEOSGS::RejectSessionInviteImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 215 · prototype

```
TFuture<TOnlineResult<FRejectSessionInvite>> UE::Online::FSessionsEOSGS::RejectSessionInviteImpl(const FRejectSessionInvite::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548044)

<a id="sym-548338"></a>

## UE::Online::FSessionsEOSGS::CheckState

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 218 · prototype

```
TOptional<FOnlineError> UE::Online::FSessionsEOSGS::CheckState(const FCreateSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0548.md#sym-547999)

<a id="sym-548339"></a>

## UE::Online::FSessionsEOSGS::CheckState

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 219 · prototype

```
TOptional<FOnlineError> UE::Online::FSessionsEOSGS::CheckState(const FJoinSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548035)

<a id="sym-548340"></a>

## UE::Online::FSessionsEOSGS::RegisterEventHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 221 · prototype

```
void UE::Online::FSessionsEOSGS::RegisterEventHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547987)

<a id="sym-548341"></a>

## UE::Online::FSessionsEOSGS::UnregisterEventHandlers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 222 · prototype

```
void UE::Online::FSessionsEOSGS::UnregisterEventHandlers()
```

[Разбор связанной реализации](symbols-0548.md#sym-547988)

<a id="sym-548342"></a>

## UE::Online::FSessionsEOSGS::HandleSessionInviteReceived

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 223 · prototype

```
void UE::Online::FSessionsEOSGS::HandleSessionInviteReceived(const EOS_Sessions_SessionInviteReceivedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547989)

<a id="sym-548343"></a>

## UE::Online::FSessionsEOSGS::HandleSessionInviteAccepted

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 224 · prototype

```
void UE::Online::FSessionsEOSGS::HandleSessionInviteAccepted(const EOS_Sessions_SessionInviteAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547991)

<a id="sym-548344"></a>

## UE::Online::FSessionsEOSGS::HandleJoinSessionAccepted

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 225 · prototype

```
void UE::Online::FSessionsEOSGS::HandleJoinSessionAccepted(const EOS_Sessions_JoinSessionAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0548.md#sym-547993)

<a id="sym-548345"></a>

## UE::Online::FSessionsEOSGS::SetHostAddress

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 227 · prototype

```
void UE::Online::FSessionsEOSGS::SetHostAddress(EOS_HSessionModification & SessionModHAndle,FString HostAddress)
```

[Разбор связанной реализации](symbols-0548.md#sym-548000)

<a id="sym-548346"></a>

## UE::Online::FSessionsEOSGS::SetJoinInProgressAllowed

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 228 · prototype

```
void UE::Online::FSessionsEOSGS::SetJoinInProgressAllowed(EOS_HSessionModification & SessionModHandle,bool bIsJoinInProgressAllowed)
```

[Разбор связанной реализации](symbols-0549.md#sym-548001)

<a id="sym-548347"></a>

## UE::Online::FSessionsEOSGS::SetInvitesAllowed

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 229 · prototype

```
void UE::Online::FSessionsEOSGS::SetInvitesAllowed(EOS_HSessionModification & SessionModHandle,bool bAreInvitesAllowed)
```

[Разбор связанной реализации](symbols-0549.md#sym-548002)

<a id="sym-548348"></a>

## UE::Online::FSessionsEOSGS::SetPermissionLevel

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 230 · prototype

```
void UE::Online::FSessionsEOSGS::SetPermissionLevel(EOS_HSessionModification & SessionModHandle,const ESessionJoinPolicy & JoinPolicy)
```

[Разбор связанной реализации](symbols-0549.md#sym-548003)

<a id="sym-548349"></a>

## UE::Online::FSessionsEOSGS::SetBucketId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 231 · prototype

```
void UE::Online::FSessionsEOSGS::SetBucketId(EOS_HSessionModification & SessionModHandle,const FString & NewBucketId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548004)

<a id="sym-548350"></a>

## UE::Online::FSessionsEOSGS::SetMaxPlayers

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 232 · prototype

```
void UE::Online::FSessionsEOSGS::SetMaxPlayers(EOS_HSessionModification & SessionModHandle,const uint32 & NewMaxPlayers)
```

[Разбор связанной реализации](symbols-0549.md#sym-548005)

<a id="sym-548351"></a>

## UE::Online::FSessionsEOSGS::AddAttribute

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 233 · prototype

```
void UE::Online::FSessionsEOSGS::AddAttribute(EOS_HSessionModification & SessionModificationHandle,const FSchemaAttributeId & Key,const FCustomSessionSetting & Value)
```

[Разбор связанной реализации](symbols-0549.md#sym-548006)

<a id="sym-548352"></a>

## UE::Online::FSessionsEOSGS::RemoveAttribute

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 234 · prototype

```
void UE::Online::FSessionsEOSGS::RemoveAttribute(EOS_HSessionModification & SessionModificationHandle,const FSchemaAttributeId & Key)
```

[Разбор связанной реализации](symbols-0549.md#sym-548007)

<a id="sym-548353"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchMaxResults

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 236 · prototype

```
void UE::Online::FSessionsEOSGS::SetSessionSearchMaxResults(FSessionSearchHandleEOSGS & SessionSearchHandle,uint32 MaxResults)
```

[Разбор связанной реализации](symbols-0549.md#sym-548022)

<a id="sym-548354"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchParameters

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 237 · prototype

```
void UE::Online::FSessionsEOSGS::SetSessionSearchParameters(FSessionSearchHandleEOSGS & SessionSearchHandle,TArray<FFindSessionsSearchFilter> Filters)
```

[Разбор связанной реализации](symbols-0549.md#sym-548023)

<a id="sym-548355"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchSessionId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 238 · prototype

```
void UE::Online::FSessionsEOSGS::SetSessionSearchSessionId(FSessionSearchHandleEOSGS & SessionSearchHandle,const FOnlineSessionId & SessionId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548024)

<a id="sym-548356"></a>

## UE::Online::FSessionsEOSGS::SetSessionSearchTargetId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 239 · prototype

```
void UE::Online::FSessionsEOSGS::SetSessionSearchTargetId(FSessionSearchHandleEOSGS & SessionSearchHandle,const FAccountId & TargetAccountId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548025)

<a id="sym-548357"></a>

## UE::Online::FSessionsEOSGS::WriteCreateSessionModificationHandle

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 244 · prototype

```
void UE::Online::FSessionsEOSGS::WriteCreateSessionModificationHandle(EOS_HSessionModification & SessionModificationHandle,const FCreateSession::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548008)

Комментарий исходника

```
Writes all values in the passed SessionSettings to the SessionModificationHandle
```

<a id="sym-548358"></a>

## UE::Online::FSessionsEOSGS::WriteUpdateSessionModificationHandle

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 249 · prototype

```
void UE::Online::FSessionsEOSGS::WriteUpdateSessionModificationHandle(EOS_HSessionModification & SessionModificationHandle,const FSessionSettingsUpdate & NewSettings)
```

[Разбор связанной реализации](symbols-0549.md#sym-548009)

Комментарий исходника

```
Writes only the new values for all updated session settings to the SessionModificationHandle
```

<a id="sym-548359"></a>

## UE::Online::FSessionsEOSGS::WriteSessionSearchHandle

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 254 · prototype

```
void UE::Online::FSessionsEOSGS::WriteSessionSearchHandle(FSessionSearchHandleEOSGS & SessionSearchHandle,const FFindSessions::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548026)

Комментарий исходника

```
Writes all relevant values set in the FindSessions parameters into the SessionSearchHandle
```

<a id="sym-548360"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 259 · prototype

```
TFuture<TDefaultErrorResult<FUpdateSessionImplEOSGS>> UE::Online::FSessionsEOSGS::UpdateSessionImplEOSGS(FUpdateSessionImplEOSGS::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548012)

Комментарий исходника

```
Internal method used by both CreateSession and UpdateSession to process a session update at the API level
```

<a id="sym-548361"></a>

## UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 264 · prototype

```
TFuture<TDefaultErrorResult<FUpdateSessionJoinabilityImpl>> UE::Online::FSessionsEOSGS::UpdateSessionJoinabilityImpl(FUpdateSessionJoinabilityImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548015)

Комментарий исходника

```
Internal method called after UpdateSessionImpl to update joinability options for a session
```

<a id="sym-548362"></a>

## UE::Online::FSessionsEOSGS::SendSingleSessionInviteImpl

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 269 · prototype

```
TFuture<TDefaultErrorResult<FSendSingleSessionInviteImpl>> UE::Online::FSessionsEOSGS::SendSingleSessionInviteImpl(FSendSingleSessionInviteImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548018)

Комментарий исходника

```
Internal method called by SendSessionInvite for every user
```

<a id="sym-548363"></a>

## UE::Online::FSessionsEOSGS::CreateSessionId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 271 · prototype

```
FOnlineSessionId UE::Online::FSessionsEOSGS::CreateSessionId(const FString & SessionId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548027)

<a id="sym-548364"></a>

## UE::Online::FSessionsEOSGS::CreateSessionInviteId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 272 · prototype

```
FSessionInviteId UE::Online::FSessionsEOSGS::CreateSessionInviteId(const FString & SessionInviteId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548028)

<a id="sym-548365"></a>

## UE::Online::FSessionsEOSGS::BuildSessionFromDetailsHandle

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 277 · prototype

```
TOnlineAsyncOpHandle<FBuildSessionFromDetailsHandle> UE::Online::FSessionsEOSGS::BuildSessionFromDetailsHandle(FBuildSessionFromDetailsHandle::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548039)

Комментарий исходника

```
Builds a session from an EOS Session Details Handle. Asynchronous due to the id resolution process
```

<a id="sym-548366"></a>

## UE::Online::FSessionsEOSGS::BuildSessionFromInvite

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 282 · prototype

```
TOnlineAsyncOpHandle<FBuildSessionFromDetailsHandle> UE::Online::FSessionsEOSGS::BuildSessionFromInvite(const FAccountId & LocalAccountId,const FString & InInviteId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548036)

Комментарий исходника

```
Builds a session from an invite id, calling BuildSessionFromDetailsHandle
```

<a id="sym-548367"></a>

## UE::Online::FSessionsEOSGS::BuildSessionFromUIEvent

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 287 · prototype

```
TOnlineAsyncOpHandle<FBuildSessionFromDetailsHandle> UE::Online::FSessionsEOSGS::BuildSessionFromUIEvent(const FAccountId & LocalAccountId,const EOS_UI_EventId & UIEventId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548037)

Комментарий исходника

```
Builds a session from a UI event id, calling BuildSessionFromDetailsHandle
```

<a id="sym-548368"></a>

## UE::Online::FSessionsEOSGS::AppendSessionToPacket

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 291 · prototype

```
void UE::Online::FSessionsEOSGS::AppendSessionToPacket(FNboSerializeToBuffer & Packet,const FSessionLAN & Session)
```

[Разбор связанной реализации](symbols-0549.md#sym-548050)

Комментарий исходника

```
FSessionsLAN
```

<a id="sym-548369"></a>

## UE::Online::FSessionsEOSGS::ReadSessionFromPacket

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 292 · prototype

```
void UE::Online::FSessionsEOSGS::ReadSessionFromPacket(FNboSerializeFromBuffer & Packet,FSessionLAN & Session)
```

[Разбор связанной реализации](symbols-0549.md#sym-548051)

<a id="sym-548370"></a>

## UE::Online::FSessionsEOSGS::FindAccountId

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGS.h, строка 294 · prototype

```
FAccountId UE::Online::FSessionsEOSGS::FindAccountId(const EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548052)

<a id="sym-548371"></a>

## UE::Online::ToServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 23 · prototype

```
EOS_EOnlineSessionPermissionLevel UE::Online::ToServiceType(const ESessionJoinPolicy & Value)
```

[Разбор связанной реализации](symbols-0549.md#sym-548053)

<a id="sym-548372"></a>

## UE::Online::FromServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 24 · prototype

```
ESessionJoinPolicy UE::Online::FromServiceType(const EOS_EOnlineSessionPermissionLevel & Value)
```

[Разбор связанной реализации](symbols-0549.md#sym-548054)

<a id="sym-548373"></a>

## UE::Online::ToServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 26 · prototype

```
EOS_ESessionAttributeAdvertisementType UE::Online::ToServiceType(const ESchemaAttributeVisibility & Value)
```

[Разбор связанной реализации](symbols-0549.md#sym-548055)

<a id="sym-548374"></a>

## UE::Online::FromServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 27 · prototype

```
ESchemaAttributeVisibility UE::Online::FromServiceType(const EOS_ESessionAttributeAdvertisementType & Value)
```

[Разбор связанной реализации](symbols-0549.md#sym-548056)

<a id="sym-548375"></a>

## UE::Online::ToServiceType

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 29 · prototype

```
EOS_EOnlineComparisonOp UE::Online::ToServiceType(const ESchemaAttributeComparisonOp & Value)
```

[Разбор связанной реализации](symbols-0549.md#sym-548057)

<a id="sym-548376"></a>

## UE::Online::FSessionAttributeConverter::FSessionAttributeConverter

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 47 · prototype

```
UE::Online::FSessionAttributeConverter::FSessionAttributeConverter(const FSchemaAttributeId & Key,const FSchemaVariant & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-548377"></a>

## UE::Online::FSessionAttributeConverter::FSessionAttributeConverter

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 49 · prototype

```
UE::Online::FSessionAttributeConverter::FSessionAttributeConverter(const TPair<FSchemaAttributeId,FSchemaVariant> & InData)
```

Реализация для этой записи пока не установлена.

<a id="sym-548378"></a>

## UE::Online::FSessionAttributeConverter::GetAttributeData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 51 · function

```
const EOS_Sessions_AttributeData & UE::Online::FSessionAttributeConverter::GetAttributeData() const
```

Границы Ctags · строки 51–51

```
51 Возвращает AttributeData
```

<a id="sym-548379"></a>

## UE::Online::FSessionAttributeConverter::FSessionAttributeConverter

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 63 · prototype

```
UE::Online::FSessionAttributeConverter::FSessionAttributeConverter(const EOS_Sessions_AttributeData & InData)
```

Реализация для этой записи пока не установлена.

<a id="sym-548380"></a>

## UE::Online::FSessionAttributeConverter::GetAttributeData

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/SessionsEOSGSTypes.h, строка 65 · function

```
const TPair<FSchemaAttributeId,FSchemaVariant> & UE::Online::FSessionAttributeConverter::GetAttributeData() const
```

Границы Ctags · строки 65–65

```
65 Возвращает AttributeData
```

<a id="sym-548381"></a>

## UE::Online::FStatsEOSGS::FStatsEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/StatsEOSGS.h, строка 27 · prototype

```
UE::Online::FStatsEOSGS::FStatsEOSGS(FOnlineServicesEpicCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548073)

<a id="sym-548382"></a>

## UE::Online::FStatsEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/StatsEOSGS.h, строка 30 · prototype

```
void UE::Online::FStatsEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548074)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-548383"></a>

## UE::Online::FStatsEOSGS::UpdateStats

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/StatsEOSGS.h, строка 33 · prototype

```
TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsEOSGS::UpdateStats(FUpdateStats::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548075)

Комментарий исходника

```
IStats
```

<a id="sym-548384"></a>

## UE::Online::FStatsEOSGS::QueryStats

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/StatsEOSGS.h, строка 34 · prototype

```
TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsEOSGS::QueryStats(FQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548081)

<a id="sym-548385"></a>

## UE::Online::FStatsEOSGS::BatchQueryStats

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/StatsEOSGS.h, строка 35 · prototype

```
TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsEOSGS::BatchQueryStats(FBatchQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548085)

<a id="sym-548386"></a>

## UE::Online::FStatsEOSGS::ReadStatsFromEOSResult

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/StatsEOSGS.h, строка 38 · prototype

```
void UE::Online::FStatsEOSGS::ReadStatsFromEOSResult(const EOS_Stats_OnQueryStatsCompleteCallbackInfo * Data,const TArray<FString> & StatNames,TMap<FString,FStatValue> & OutStats)
```

[Разбор связанной реализации](symbols-0549.md#sym-548080)

<a id="sym-548387"></a>

## UE::Online::FTitleFileEOSGS::FTitleFileEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 36 · prototype

```
UE::Online::FTitleFileEOSGS::FTitleFileEOSGS(FOnlineServicesEpicCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548090)

<a id="sym-548388"></a>

## UE::Online::FTitleFileEOSGS::~FTitleFileEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 37 · prototype

```
UE::Online::FTitleFileEOSGS::~FTitleFileEOSGS()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548389"></a>

## UE::Online::FTitleFileEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 40 · prototype

```
void UE::Online::FTitleFileEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548091)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548390"></a>

## UE::Online::FTitleFileEOSGS::UpdateConfig

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 41 · prototype

```
void UE::Online::FTitleFileEOSGS::UpdateConfig()
```

[Разбор связанной реализации](symbols-0549.md#sym-548092)

<a id="sym-548391"></a>

## UE::Online::FTitleFileEOSGS::EnumerateFiles

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 44 · prototype

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileEOSGS::EnumerateFiles(FTitleFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548093)

Комментарий исходника

```
ITitleFile
```

<a id="sym-548392"></a>

## UE::Online::FTitleFileEOSGS::GetEnumeratedFiles

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 45 · prototype

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileEOSGS::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548097)

<a id="sym-548393"></a>

## UE::Online::FTitleFileEOSGS::ReadFile

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 46 · prototype

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileEOSGS::ReadFile(FTitleFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548099)

<a id="sym-548394"></a>

## UE::Online::FTitleFileEOSGS::OnReadFileDataStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 55 · prototype

```
EOS_TitleStorage_EReadResult EOS_CALL UE::Online::FTitleFileEOSGS::OnReadFileDataStatic(const EOS_TitleStorage_ReadFileDataCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0549.md#sym-548103)

<a id="sym-548395"></a>

## UE::Online::FTitleFileEOSGS::OnFileTransferProgressStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 56 · prototype

```
void EOS_CALL UE::Online::FTitleFileEOSGS::OnFileTransferProgressStatic(const EOS_TitleStorage_FileTransferProgressCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0549.md#sym-548104)

<a id="sym-548396"></a>

## UE::Online::FTitleFileEOSGS::OnReadFileCompleteStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/TitleFileEOSGS.h, строка 57 · prototype

```
void EOS_CALL UE::Online::FTitleFileEOSGS::OnReadFileCompleteStatic(const EOS_TitleStorage_ReadFileCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0549.md#sym-548105)

<a id="sym-548397"></a>

## UE::Online::FUserFileEOSGS::FUserFileEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 34 · prototype

```
UE::Online::FUserFileEOSGS::FUserFileEOSGS(FOnlineServicesEpicCommon & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548106)

<a id="sym-548398"></a>

## UE::Online::FUserFileEOSGS::~FUserFileEOSGS

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 35 · prototype

```
UE::Online::FUserFileEOSGS::~FUserFileEOSGS()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548399"></a>

## UE::Online::FUserFileEOSGS::Initialize

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 38 · prototype

```
void UE::Online::FUserFileEOSGS::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548107)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548400"></a>

## UE::Online::FUserFileEOSGS::UpdateConfig

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 39 · prototype

```
void UE::Online::FUserFileEOSGS::UpdateConfig()
```

[Разбор связанной реализации](symbols-0549.md#sym-548108)

<a id="sym-548401"></a>

## UE::Online::FUserFileEOSGS::EnumerateFiles

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 42 · prototype

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileEOSGS::EnumerateFiles(FUserFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548109)

Комментарий исходника

```
IUserFile
```

<a id="sym-548402"></a>

## UE::Online::FUserFileEOSGS::GetEnumeratedFiles

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 43 · prototype

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileEOSGS::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548113)

<a id="sym-548403"></a>

## UE::Online::FUserFileEOSGS::ReadFile

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 44 · prototype

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileEOSGS::ReadFile(FUserFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548115)

<a id="sym-548404"></a>

## UE::Online::FUserFileEOSGS::WriteFile

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 45 · prototype

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileEOSGS::WriteFile(FUserFileWriteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548120)

<a id="sym-548405"></a>

## UE::Online::FUserFileEOSGS::CopyFile

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 46 · prototype

```
TOnlineAsyncOpHandle<FUserFileCopyFile> UE::Online::FUserFileEOSGS::CopyFile(FUserFileCopyFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548123)

<a id="sym-548406"></a>

## UE::Online::FUserFileEOSGS::DeleteFile

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 47 · prototype

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileEOSGS::DeleteFile(FUserFileDeleteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548126)

<a id="sym-548407"></a>

## UE::Online::FUserFileEOSGS::OnReadFileDataStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 56 · prototype

```
EOS_PlayerDataStorage_EReadResult EOS_CALL UE::Online::FUserFileEOSGS::OnReadFileDataStatic(const EOS_PlayerDataStorage_ReadFileDataCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0549.md#sym-548129)

<a id="sym-548408"></a>

## UE::Online::FUserFileEOSGS::OnReadFileCompleteStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 57 · prototype

```
void EOS_CALL UE::Online::FUserFileEOSGS::OnReadFileCompleteStatic(const EOS_PlayerDataStorage_ReadFileCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0549.md#sym-548130)

<a id="sym-548409"></a>

## UE::Online::FUserFileEOSGS::OnWriteFileDataStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 59 · prototype

```
EOS_PlayerDataStorage_EWriteResult EOS_CALL UE::Online::FUserFileEOSGS::OnWriteFileDataStatic(const EOS_PlayerDataStorage_WriteFileDataCallbackInfo * Data,void * OutDataBuffer,uint32_t * OutDataWritten)
```

[Разбор связанной реализации](symbols-0549.md#sym-548131)

<a id="sym-548410"></a>

## UE::Online::FUserFileEOSGS::OnWriteFileCompleteStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 60 · prototype

```
void EOS_CALL UE::Online::FUserFileEOSGS::OnWriteFileCompleteStatic(const EOS_PlayerDataStorage_WriteFileCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0549.md#sym-548132)

<a id="sym-548411"></a>

## UE::Online::FUserFileEOSGS::OnFileTransferProgressStatic

Plugins/Online/OnlineServicesEOSGS/Source/Public/Online/UserFileEOSGS.h, строка 62 · prototype

```
void EOS_CALL UE::Online::FUserFileEOSGS::OnFileTransferProgressStatic(const EOS_PlayerDataStorage_FileTransferProgressCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0549.md#sym-548133)

<a id="sym-548412"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::GetLoginTranslatorTraits

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EOSAuthLoginOptionsCommon.cpp, строка 15 · function

```
const FEOSAuthTranslationTraits * UE::Online::FEOSAuthLoginOptionsCommon::GetLoginTranslatorTraits(FName Name)
```

AST · строки 15–30

```
17 Объявляет — static const TMap<FName, FEOSAuthTranslationTraits> SupportedLoginTranslatorTraits = { { LoginCredentialsType::Password, { EOS_ELoginCredentialType::EOS_LCT_Password, EEOSAuthTranslationFlags::SetId | EEOSAuthTranslationFlags::SetTokenFromString } }, { LoginCredentialsType::ExchangeCode, { EOS_ELoginCredentialType::EOS_LCT_ExchangeCode, EEOSAuthTranslationFlags::SetTokenFromString } }, { LoginCredentialsType::PersistentAuth, { EOS_ELoginCredentialType::EOS_LCT_PersistentAuth, EEOSAuthTranslationFlags::None } }, { LoginCredentialsType::Developer, { EOS_ELoginCredentialType::EOS_LCT_Developer, EEOSAuthTranslationFlags::SetId | EEOSAuthTranslationFlags::SetTokenFromString } }, { LoginCredentialsType::RefreshToken, { EOS_ELoginCredentialType::EOS_LCT_RefreshToken, EEOSAuthTranslationFlags::SetTokenFromString } }, { LoginCredentialsType::AccountPortal, { EOS_ELoginCredentialType::EOS_LCT_AccountPortal, EEOSAuthTranslationFlags::SetId | EEOSAuthTranslationFlags::SetTokenFromString } }, { LoginCredentialsType::ExternalAuth, { EOS_ELoginCredentialType::EOS_LCT_ExternalAuth, EEOSAuthTranslationFlags::SetTokenFromExternalAuth } }, { CompatibilityLoginCredentialsType::Password, { EOS_ELoginCredentialType::EOS_LCT_Password, EEOSAuthTranslationFlags::SetId | EEOSAuthTranslationFlags::SetTokenFromString } }, { CompatibilityLoginCredentialsType::Developer, { EOS_ELoginCredentialType::EOS_LCT_Developer, EEOSAuthTranslationFlags::SetId | EEOSAuthTranslationFlags::SetTokenFromString } }, };
29 Возвращает SupportedLoginTranslatorTraits.Find(Name)
```

<a id="sym-548413"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::GetExternalAuthTranslationTraits

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EOSAuthLoginOptionsCommon.cpp, строка 32 · function

```
const FEOSExternalAuthTranslationTraits * UE::Online::FEOSAuthLoginOptionsCommon::GetExternalAuthTranslationTraits(FName ExternalAuthType)
```

AST · строки 32–56

```
34 Объявляет — static const TMap<FName, FEOSExternalAuthTranslationTraits> SupportedExternalAuthTraits = { { ExternalLoginType::Epic, { EOS_EExternalCredentialType::EOS_ECT_EPIC, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::SteamSessionTicket, { EOS_EExternalCredentialType::EOS_ECT_STEAM_SESSION_TICKET, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::PsnIdToken, { EOS_EExternalCredentialType::EOS_ECT_PSN_ID_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::XblXstsToken, { EOS_EExternalCredentialType::EOS_ECT_XBL_XSTS_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::DiscordAccessToken, { EOS_EExternalCredentialType::EOS_ECT_DISCORD_ACCESS_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::GogSessionTicket, { EOS_EExternalCredentialType::EOS_ECT_GOG_SESSION_TICKET, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::NintendoIdToken, { EOS_EExternalCredentialType::EOS_ECT_NINTENDO_ID_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::NintendoNsaIdToken, { EOS_EExternalCredentialType::EOS_ECT_NINTENDO_NSA_ID_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NintendoNsaId } }, { ExternalLoginType::UplayAccessToken, { EOS_EExternalCredentialType::EOS_ECT_UPLAY_ACCESS_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::OpenIdAccessToken, { EOS_EExternalCredentialType::EOS_ECT_OPENID_ACCESS_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::DeviceIdAccessToken, { EOS_EExternalCredentialType::EOS_ECT_DEVICEID_ACCESS_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::AppleIdToken, { EOS_EExternalCredentialType::EOS_ECT_APPLE_ID_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::GoogleIdToken, { EOS_EExternalCredentialType::EOS_ECT_GOOGLE_ID_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::OculusUserIdNonce, { EOS_EExternalCredentialType::EOS_ECT_OCULUS_USERID_NONCE, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::ItchioJwt, { EOS_EExternalCredentialType::EOS_ECT_ITCHIO_JWT, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::ItchioKey, { EOS_EExternalCredentialType::EOS_ECT_ITCHIO_KEY, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::EpicIdToken, { EOS_EExternalCredentialType::EOS_ECT_EPIC_ID_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, { ExternalLoginType::AmazonAccessToken, { EOS_EExternalCredentialType::EOS_ECT_AMAZON_ACCESS_TOKEN, EOS_ELinkAccountFlags::EOS_LA_NoFlags } }, };
55 Возвращает SupportedExternalAuthTraits.Find(ExternalAuthType)
```

<a id="sym-548414"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EOSAuthLoginOptionsCommon.cpp, строка 58 · function

```
UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon(FEOSAuthLoginOptionsCommon && Other)
```

AST · строки 58–61

```
60 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-548415"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::operator =

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EOSAuthLoginOptionsCommon.cpp, строка 63 · function

```
FEOSAuthLoginOptionsCommon & UE::Online::FEOSAuthLoginOptionsCommon::operator =(FEOSAuthLoginOptionsCommon && Other)
```

Границы Ctags · строки 63–90

```
65 Записывает в CredentialsData значение Other.CredentialsData
68 Если (CredentialsData.Id)
70   Записывает в IdUtf8 значение MoveTemp(Other.IdUtf8)
71   Записывает в CredentialsData.Id значение IdUtf8.GetData()
73 Если (CredentialsData.Token)
75   Записывает в TokenUtf8 значение MoveTemp(Other.TokenUtf8)
76   Записывает в CredentialsData.Token значение TokenUtf8.GetData()
77   Записывает в LinkAccountFlags значение Other.LinkAccountFlags
79 Если (CredentialsData.SystemAuthCredentialsOptions)
84 Записывает в Credentials значение &CredentialsData
85 Записывает в ApiVersion значение Other.ApiVersion
86 Записывает в ScopeFlags значение Other.ScopeFlags
88 Записывает в Other.Credentials значение nullptr
89 Возвращает *this
```

<a id="sym-548416"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EOSAuthLoginOptionsCommon.cpp, строка 92 · function

```
UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon()
```

AST · строки 92–109

```
95 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_LOGIN_API_LATEST, 3)
96 Записывает в ApiVersion значение 3
97 Записывает в Credentials значение &CredentialsData
98 Записывает в ScopeFlags значение EOS_EAuthScopeFlags::EOS_AS_NoFlags
99 Записывает в LoginFlags значение 0
102 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_CREDENTIALS_API_LATEST, 4)
103 Записывает в CredentialsData.ApiVersion значение 4
104 Записывает в CredentialsData.Id значение nullptr
105 Записывает в CredentialsData.Token значение nullptr
106 Записывает в CredentialsData.Type значение EOS_ELoginCredentialType::EOS_LCT_Password
107 Записывает в CredentialsData.SystemAuthCredentialsOptions значение nullptr
108 Записывает в CredentialsData.ExternalType значение EOS_EExternalCredentialType::EOS_ECT_EPIC
```

<a id="sym-548417"></a>

## UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicAccountIdResolver.cpp, строка 10 · function

```
TFunction<TFuture<FAccountId> (FOnlineAsyncOp & InAsyncOp,const EOS_EpicAccountId EpicAccountId)> UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdFn()
```

AST · строки 10–21

```
12 Возвращает [this](FOnlineAsyncOp& InAsyncOp, const EOS_EpicAccountId& EpicAccountId) { const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId")); if (!ensure(LocalAccountIdPtr)) { return MakeFulfilledPromise<FAccountId>().GetFuture(); } return ResolveAccountId(*LocalAccountIdPtr, EpicAccountId); }
```

<a id="sym-548418"></a>

## UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdFn::__anon279394aa0102

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicAccountIdResolver.cpp, строка 13 · function

```
UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdFn::__anon279394aa0102(FOnlineAsyncOp& InAsyncOp, const EOS_EpicAccountId& EpicAccountId)
```

Лямбда AST · строки 13–20

```
12 Захват лямбды — [this]
14 Объявляет — const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId"));
15 Если (!ensure(LocalAccountIdPtr))
17   Возвращает MakeFulfilledPromise<FAccountId>().GetFuture()
19 Возвращает ResolveAccountId(*LocalAccountIdPtr, EpicAccountId)
```

<a id="sym-548419"></a>

## UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdsFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicAccountIdResolver.cpp, строка 23 · function

```
TFunction<TFuture<TArray<FAccountId>> (FOnlineAsyncOp & InAsyncOp,const TArray<EOS_EpicAccountId> & EpicAccountIds)> UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdsFn()
```

AST · строки 23–34

```
25 Возвращает [this](FOnlineAsyncOp& InAsyncOp, const TArray<EOS_EpicAccountId>& EpicAccountIds) { const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId")); if (!ensure(LocalAccountIdPtr)) { return MakeFulfilledPromise<TArray<FAccountId>>().GetFuture(); } return ResolveAccountIds(*LocalAccountIdPtr, EpicAccountIds); }
```

<a id="sym-548420"></a>

## UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdsFn::__anon279394aa0202

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicAccountIdResolver.cpp, строка 26 · function

```
UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdsFn::__anon279394aa0202(FOnlineAsyncOp& InAsyncOp, const TArray<EOS_EpicAccountId>& EpicAccountIds)
```

Лямбда AST · строки 26–33

```
25 Захват лямбды — [this]
27 Объявляет — const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId"));
28 Если (!ensure(LocalAccountIdPtr))
30   Возвращает MakeFulfilledPromise<TArray<FAccountId>>().GetFuture()
32 Возвращает ResolveAccountIds(*LocalAccountIdPtr, EpicAccountIds)
```

<a id="sym-548421"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicProductUserIdResolver.cpp, строка 10 · function

```
TFunction<TFuture<FAccountId> (FOnlineAsyncOp & InAsyncOp,const EOS_ProductUserId ProductUserId)> UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdFn()
```

AST · строки 10–21

```
12 Возвращает [this](FOnlineAsyncOp& InAsyncOp, const EOS_ProductUserId& ProductUserId) { const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId")); if (!ensure(LocalAccountIdPtr)) { return MakeFulfilledPromise<FAccountId>().GetFuture(); } return ResolveAccountId(*LocalAccountIdPtr, ProductUserId); }
```

<a id="sym-548422"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdFn::__anond0e4d0fd0102

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicProductUserIdResolver.cpp, строка 13 · function

```
UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdFn::__anond0e4d0fd0102(FOnlineAsyncOp& InAsyncOp, const EOS_ProductUserId& ProductUserId)
```

Лямбда AST · строки 13–20

```
12 Захват лямбды — [this]
14 Объявляет — const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId"));
15 Если (!ensure(LocalAccountIdPtr))
17   Возвращает MakeFulfilledPromise<FAccountId>().GetFuture()
19 Возвращает ResolveAccountId(*LocalAccountIdPtr, ProductUserId)
```

<a id="sym-548423"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdsFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicProductUserIdResolver.cpp, строка 23 · function

```
TFunction<TFuture<TArray<FAccountId>> (FOnlineAsyncOp & InAsyncOp,const TArray<EOS_ProductUserId> & ProductUserIds)> UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdsFn()
```

AST · строки 23–34

```
25 Возвращает [this](FOnlineAsyncOp& InAsyncOp, const TArray<EOS_ProductUserId>& ProductUserIds) { const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId")); if (!ensure(LocalAccountIdPtr)) { return MakeFulfilledPromise<TArray<FAccountId>>().GetFuture(); } return ResolveAccountIds(*LocalAccountIdPtr, ProductUserIds); }
```

<a id="sym-548424"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdsFn::__anond0e4d0fd0202

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/EpicProductUserIdResolver.cpp, строка 26 · function

```
UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdsFn::__anond0e4d0fd0202(FOnlineAsyncOp& InAsyncOp, const TArray<EOS_ProductUserId>& ProductUserIds)
```

Лямбда AST · строки 26–33

```
25 Захват лямбды — [this]
27 Объявляет — const FAccountId* LocalAccountIdPtr = InAsyncOp.Data.Get<FAccountId>(TEXT("LocalAccountId"));
28 Если (!ensure(LocalAccountIdPtr))
30   Возвращает MakeFulfilledPromise<TArray<FAccountId>>().GetFuture()
32 Возвращает ResolveAccountIds(*LocalAccountIdPtr, ProductUserIds)
```

<a id="sym-548425"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::Get

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 13 · prototype

```
const TSharedRef<const IOnlineErrorDetails,ESPMode::ThreadSafe> & UE::Online::Errors::FOnlineErrorDetailsEOS::Get()
```

[Разбор связанной реализации](symbols-0549.md#sym-548429)

<a id="sym-548426"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::GetFriendlyErrorCode

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 15 · prototype

```
FString UE::Online::Errors::FOnlineErrorDetailsEOS::GetFriendlyErrorCode(const FOnlineError & OnlineError) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548430)

<a id="sym-548427"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::GetText

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 17 · prototype

```
FText UE::Online::Errors::FOnlineErrorDetailsEOS::GetText(const FOnlineError & OnlineError) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548431)

<a id="sym-548428"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::GetLogString

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 18 · prototype

```
FString UE::Online::Errors::FOnlineErrorDetailsEOS::GetLogString(const FOnlineError & OnlineError) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548432)

<a id="sym-548429"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::Get

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 21 · function

```
const TSharedRef<const IOnlineErrorDetails,ESPMode::ThreadSafe> & UE::Online::Errors::FOnlineErrorDetailsEOS::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static TSharedRef<const IOnlineErrorDetails, ESPMode::ThreadSafe> Instance = MakeShared<FOnlineErrorDetailsEOS>();
24 Возвращает Instance
```

<a id="sym-548430"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::GetFriendlyErrorCode

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 27 · function

```
FString UE::Online::Errors::FOnlineErrorDetailsEOS::GetFriendlyErrorCode(const FOnlineError & OnlineError) const
```

AST · строки 27–31

```
29 Объявляет — const EOS_EResult EosResult = EOS_EResult(OnlineError.GetValue());
30 Возвращает LexToString(EosResult)
```

<a id="sym-548431"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::GetText

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 33 · function

```
FText UE::Online::Errors::FOnlineErrorDetailsEOS::GetText(const FOnlineError & OnlineError) const
```

AST · строки 33–37

```
35 Объявляет — const EOS_EResult EosResult = EOS_EResult(OnlineError.GetValue());
36 Возвращает FText::FromString(LexToString(EosResult))
```

<a id="sym-548432"></a>

## UE::Online::Errors::FOnlineErrorDetailsEOS::GetLogString

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 39 · function

```
FString UE::Online::Errors::FOnlineErrorDetailsEOS::GetLogString(const FOnlineError & OnlineError) const
```

AST · строки 39–43

```
41 Объявляет — const EOS_EResult EosResult = EOS_EResult(OnlineError.GetValue());
42 Возвращает LexToString(EosResult)
```

<a id="sym-548433"></a>

## UE::Online::Errors::MapCommonEOSError

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 46 · function

```
FOnlineError UE::Online::Errors::MapCommonEOSError(FOnlineError && Error,EOS_EResult Result)
```

AST · строки 46–74

```
48 Выбор ветви — switch (Result)
50   Ветка EOS_EResult::EOS_Success
50     Возвращает Errors::Success(MoveTemp(Error))
51   Ветка EOS_EResult::EOS_NoConnection
51     Возвращает Errors::NoConnection(MoveTemp(Error))
52   Ветка EOS_EResult::EOS_InvalidCredentials
52     Возвращает Errors::InvalidCreds(MoveTemp(Error))
53   Ветка EOS_EResult::EOS_InvalidUser
53     Возвращает Errors::InvalidUser(MoveTemp(Error))
54   Ветка EOS_EResult::EOS_InvalidAuth
54     Возвращает Errors::InvalidAuth(MoveTemp(Error))
55   Ветка EOS_EResult::EOS_AccessDenied
55     Возвращает Errors::AccessDenied(MoveTemp(Error))
56   Ветка EOS_EResult::EOS_MissingPermissions
56     Возвращает Errors::AccessDenied(MoveTemp(Error))
57   Ветка EOS_EResult::EOS_TooManyRequests
57     Возвращает Errors::TooManyRequests(MoveTemp(Error))
58   Ветка EOS_EResult::EOS_AlreadyPending
58     Возвращает Errors::AlreadyPending(MoveTemp(Error))
59   Ветка EOS_EResult::EOS_InvalidParameters
59     Возвращает Errors::InvalidParams(MoveTemp(Error))
60   Ветка EOS_EResult::EOS_InvalidRequest
60     Возвращает Errors::InvalidParams(MoveTemp(Error))
61   Ветка EOS_EResult::EOS_UnrecognizedResponse
61     Возвращает Errors::InvalidResults(MoveTemp(Error))
62   Ветка EOS_EResult::EOS_IncompatibleVersion
62     Возвращает Errors::IncompatibleVersion(MoveTemp(Error))
63   Ветка EOS_EResult::EOS_NotConfigured
63     Возвращает Errors::NotConfigured(MoveTemp(Error))
64   Ветка EOS_EResult::EOS_NotImplemented
64     Возвращает Errors::NotImplemented(MoveTemp(Error))
65   Ветка EOS_EResult::EOS_Canceled
65     Возвращает Errors::Cancelled(MoveTemp(Error))
66   Ветка EOS_EResult::EOS_NotFound
66     Возвращает Errors::NotFound(MoveTemp(Error))
67   Ветка EOS_EResult::EOS_OperationWillRetry
67     Возвращает Errors::WillRetry(MoveTemp(Error))
68   Ветка EOS_EResult::EOS_NoChange
68     Возвращает Errors::NoChange(MoveTemp(Error))
69   Ветка EOS_EResult::EOS_VersionMismatch
69     Возвращает Errors::IncompatibleVersion(MoveTemp(Error))
70   Ветка EOS_EResult::EOS_LimitExceeded
70     Возвращает Errors::TooManyRequests(MoveTemp(Error))
71   Ветка EOS_EResult::EOS_TimedOut
71     Возвращает Errors::Timeout(MoveTemp(Error))
72   Ветка default
72     Возвращает MoveTemp(Error)
```

<a id="sym-548434"></a>

## UE::Online::Errors::ErrorCodeFromEOSResult

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 76 · function

```
ErrorCodeType UE::Online::Errors::ErrorCodeFromEOSResult(EOS_EResult EosResult)
```

AST · строки 76–79

```
78 Возвращает Errors::ErrorCode::Create(Errors::ErrorCode::Category::EOS_System, Errors::ErrorCode::Category::EOS, uint32(EosResult))
```

<a id="sym-548435"></a>

## UE::Online::Errors::FromEOSResult

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineErrorEpicCommon.cpp, строка 81 · function

```
FOnlineError UE::Online::Errors::FromEOSResult(EOS_EResult EosResult,FErrorMapperEosFn && MapperFn)
```

AST · строки 81–84

```
83 Возвращает MapperFn(FOnlineError(ErrorCodeFromEOSResult(EosResult), FOnlineErrorDetailsEOS::Get()), EosResult)
```

<a id="sym-548436"></a>

## UE::Online::FOnlineServicesEpicCommon::FOnlineServicesEpicCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 23 · function

```
UE::Online::FOnlineServicesEpicCommon::FOnlineServicesEpicCommon(const FString & InServiceConfigName,FName InInstanceName,FName InInstanceConfigName)
```

AST · строки 23–26

```
24 Инициализирует — : Super(InServiceConfigName, InInstanceName, InInstanceConfigName)
25 Пустое тело функции.
```

<a id="sym-548437"></a>

## UE::Online::FOnlineServicesEpicCommon::PreInit

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 28 · function

```
bool UE::Online::FOnlineServicesEpicCommon::PreInit()
```

AST · строки 28–40

```
30 Объявляет — FOnlineServicesEpicCommonPlatformFactory& PlatformFactory = FOnlineServicesEpicCommonPlatformFactory::Get();
31 Записывает в EOSPlatformHandle значение PlatformFactory.CreatePlatform(InstanceName, InstanceConfigName)
33 Если (!EOSPlatformHandle)
35   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s] InstanceName=%ls InstanceConfigName=%ls EOSPlatformHandle=nullptr.", __FUNCTION__, *InstanceName.ToString(), *InstanceConfigName.ToString())
36   Возвращает false
39 Возвращает true
```

<a id="sym-548438"></a>

## UE::Online::FOnlineServicesEpicCommon::UpdateConfig

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 42 · function

```
void UE::Online::FOnlineServicesEpicCommon::UpdateConfig()
```

AST · строки 42–49

```
44 Вызывает Super::UpdateConfig()
46 Объявляет — FOnlineServicesEpicCommonConfig Config;
47 Вызывает LoadConfig(Config)
48 Записывает в bEnableAsyncOpFastTick значение Config.bEnableAsyncOpFastTick
```

<a id="sym-548439"></a>

## UE::Online::FOnlineServicesEpicCommon::AddEOSSDKFastTick

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 51 · function

```
void UE::Online::FOnlineServicesEpicCommon::AddEOSSDKFastTick(FOnlineAsyncOp & InAsyncOp)
```

AST · строки 51–61

```
53 Если (bEnableAsyncOpFastTick)
55   Если (EOSPlatformHandle)
57     Объявляет — TSharedPtr<IEOSFastTickLock> FastTickLock = EOSPlatformHandle->GetFastTickLock();
58     Вызывает InAsyncOp.Data.Set<TSharedPtr<IEOSFastTickLock>>(UE_ONLINE_EOS_KEY_NAME_FAST_TICK_LOCK, FastTickLock)
```

<a id="sym-548440"></a>

## UE::Online::FOnlineServicesEpicCommon::RemoveEOSSDKFastTick

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 63 · function

```
void UE::Online::FOnlineServicesEpicCommon::RemoveEOSSDKFastTick(FOnlineAsyncOp & InAsyncOp)
```

AST · строки 63–70

```
65 Если (TSharedPtr<IEOSFastTickLock>* FastTickLock = InAsyncOp.Data.Get<TSharedPtr<IEOSFastTickLock>>(UE_ONLINE_EOS_KEY_NAME_FAST_TICK_LOCK))
68   Вызывает FastTickLock->Reset()
```

<a id="sym-548441"></a>

## UE::Online::FOnlineServicesEpicCommon::WarnIfEncryptionKeyMissing

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 72 · function

```
void UE::Online::FOnlineServicesEpicCommon::WarnIfEncryptionKeyMissing(const FString & InterfaceName) const
```

AST · строки 72–91

```
74 Если (IEOSSDKManager* Manager = IEOSSDKManager::Get())
76   Объявляет — const FString& PlatformConfigName = GetEOSPlatformHandle()->GetConfigName();
77   Если (const FEOSSDKPlatformConfig* Config = Manager->GetPlatformConfig(PlatformConfigName))
79     Объявляет — const FString& EncryptionKey = Config->EncryptionKey;
80     Если (EncryptionKey.IsEmpty())
82       Вызывает UE_LOGF(LogOnlineServices, Verbose, "%ls interface not available due to missing ClientEncryptionKey in config.", *InterfaceName)
84     Иначе
87       Вызывает UE_LOGF(LogOnlineServices, Warning, "%ls interface not available despite encryption key being present.", *InterfaceName)
```

<a id="sym-548442"></a>

## UE::Online::FOnlineServicesEpicCommon::FlushTick

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 93 · function

```
void UE::Online::FOnlineServicesEpicCommon::FlushTick(float DeltaSeconds)
```

AST · строки 93–98

```
95 Вызывает Super::FlushTick(DeltaSeconds)
97 Вызывает GetEOSPlatformHandle()->Tick()
```

<a id="sym-548443"></a>

## UE::Online::EOnlinePlatformType_To_EOS_OnlinePlatformType

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 100 · function

```
EOS_OnlinePlatformType UE::Online::EOnlinePlatformType_To_EOS_OnlinePlatformType(const EOnlinePlatformType & InType)
```

AST · строки 100–112

```
102 Выбор ветви — switch (InType)
104   Ветка EOnlinePlatformType::Epic
104     Возвращает EOS_OPT_Epic
105   Ветка EOnlinePlatformType::Steam
105     Возвращает EOS_OPT_Steam
106   Ветка EOnlinePlatformType::PSN
106     Возвращает EOS_OPT_PSN
107   Ветка EOnlinePlatformType::Nintendo
107     Возвращает EOS_OPT_Nintendo
108   Ветка EOnlinePlatformType::XBL
108     Возвращает EOS_OPT_XBL
109   Ветка default
109     Вызывает checkNoEntry()
110   Ветка EOnlinePlatformType::Unknown
110     Возвращает EOS_OPT_Unknown
```

<a id="sym-548444"></a>

## UE::Online::EOS_OnlinePlatformType_To_EOnlinePlatformType

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommon.cpp, строка 114 · function

```
EOnlinePlatformType UE::Online::EOS_OnlinePlatformType_To_EOnlinePlatformType(const EOS_OnlinePlatformType & InType)
```

AST · строки 114–145

```
116 Если (InType == EOS_OPT_Epic)
118   Возвращает EOnlinePlatformType::Epic
120 Иначе
120   Если (InType == EOS_OPT_Steam)
122     Возвращает EOnlinePlatformType::Steam
124   Иначе
124     Если (InType == EOS_OPT_PSN)
126       Возвращает EOnlinePlatformType::PSN
128     Иначе
128       Если (InType == EOS_OPT_Nintendo)
130         Возвращает EOnlinePlatformType::Nintendo
132       Иначе
132         Если (InType == EOS_OPT_XBL)
134           Возвращает EOnlinePlatformType::XBL
136         Иначе
136           Если (InType == EOS_OPT_Unknown)
138             Возвращает EOnlinePlatformType::Unknown
140           Иначе
142             Вызывает checkNoEntry()
143             Возвращает EOnlinePlatformType::Unknown
```

<a id="sym-548445"></a>

## UE::Online::FOnlineServicesEpicCommonModule::StartupModule

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonModule.cpp, строка 13 · function

```
void UE::Online::FOnlineServicesEpicCommonModule::StartupModule()
```

AST · строки 13–20

```
15 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("OnlineServicesInterface"))
16 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("EOSShared"))
19 Вызывает FOnlineServicesEpicCommonPlatformFactory::Get()
```

<a id="sym-548446"></a>

## UE::Online::FOnlineServicesEpicCommonModule::ShutdownModule

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonModule.cpp, строка 22 · function

```
void UE::Online::FOnlineServicesEpicCommonModule::ShutdownModule()
```

Передаёт управление UE::Online::FOnlineServicesEpicCommonPlatformFactory::TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает UE::Online::FOnlineServicesEpicCommonPlatformFactory::TearDown()
```

<a id="sym-548447"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(UE::Online::FOnlineServicesEpicCommonModule,OnlineServicesEpicCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-548448"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::Get

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.cpp, строка 20 · function

```
FOnlineServicesEpicCommonPlatformFactory & UE::Online::FOnlineServicesEpicCommonPlatformFactory::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает TLazySingleton<FOnlineServicesEpicCommonPlatformFactory>::Get()
```

<a id="sym-548449"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::TearDown

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.cpp, строка 25 · function

```
void UE::Online::FOnlineServicesEpicCommonPlatformFactory::TearDown()
```

AST · строки 25–28

```
27 Возвращает TLazySingleton<FOnlineServicesEpicCommonPlatformFactory>::TearDown()
```

<a id="sym-548450"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::CreatePlatform

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.cpp, строка 30 · function

```
IEOSPlatformHandlePtr UE::Online::FOnlineServicesEpicCommonPlatformFactory::CreatePlatform(FName InstanceName,FName InstanceConfigName)
```

AST · строки 30–78

```
32 Объявляет — const FName EOSSharedModuleName = TEXT("EOSShared");
33 Если (!FModuleManager::Get().IsModuleLoaded(EOSSharedModuleName))
35   Вызывает FModuleManager::Get().LoadModuleChecked(EOSSharedModuleName)
38 Объявляет — IEOSSDKManager* const SDKManager = IEOSSDKManager::Get();
39 Если (!SDKManager)
41   Вызывает UE_LOGF(LogOnlineServices, Error, "[FOnlineServicesEpicCommonPlatformFactory::CreatePlatform] EOSSDK has not been loaded.")
42   Возвращает {}
45 Если (!SDKManager->IsInitialized())
47   Вызывает UE_LOGF(LogOnlineServices, Error, "[FOnlineServicesEpicCommonPlatformFactory::CreatePlatform] EOSSDK has not been initialized.")
48   Возвращает {}
51 Объявляет — FString PlatformConfigName;
52 Если (!InstanceConfigName.IsNone())
54   Записывает в PlatformConfigName значение InstanceConfigName.ToString()
56 Если (PlatformConfigName.IsEmpty())
58   Записывает в PlatformConfigName значение LoadEOSPlatformConfig(SDKManager)
60 Если (PlatformConfigName.IsEmpty())
63   Записывает в PlatformConfigName значение SDKManager->GetDefaultPlatformConfigName()
64   Если (PlatformConfigName.IsEmpty())
66     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FOnlineServicesEpicCommonPlatformFactory::CreatePlatform] Could not find platform config.")
67     Возвращает {}
71 Объявляет — IEOSPlatformHandlePtr EOSPlatformHandle = SDKManager->CreatePlatform(PlatformConfigName, InstanceName);
72 Если (!EOSPlatformHandle)
74   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FOnlineServicesEpicCommonPlatformFactory::CreatePlatform] Failed to create platform.")
77 Возвращает EOSPlatformHandle
```

<a id="sym-548451"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::LoadEOSPlatformConfig

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.cpp, строка 80 · function

```
FString UE::Online::FOnlineServicesEpicCommonPlatformFactory::LoadEOSPlatformConfig(IEOSSDKManager * const SDKManager)
```

AST · строки 80–170

```
83 Объявляет — FString ConfigSectionName = FString::Printf(TEXT("OnlineServices.EOS"));
84 Если (!GConfig->DoesSectionExist(*ConfigSectionName, GEngineIni))
86   Возвращает FString()
90 Объявляет — FString PlatformConfigName;
91 Вызывает GConfig->GetString(*ConfigSectionName, TEXT("PlatformConfigName"), PlatformConfigName, GEngineIni)
92 Если (!PlatformConfigName.IsEmpty())
94   Возвращает PlatformConfigName
98 Если (SDKManager->GetPlatformConfig(ConfigSectionName))
100   Возвращает ConfigSectionName
104 Объявляет — FEOSSDKPlatformConfig PlatformConfig;
105 Записывает в PlatformConfig.Name значение ConfigSectionName
107 Вызывает GConfig->GetString(*ConfigSectionName, TEXT("ProductId"), PlatformConfig.ProductId, GEngineIni)
108 Если (PlatformConfig.ProductId.IsEmpty())
111   Возвращает FString()
116 Вызывает UE_LOGF(LogOnlineServices, Warning, "[LoadEOSPlatformConfig] Using legacy config from %ls, use EOSShared named config instead.", *ConfigSectionName)
118 Вызывает GConfig->GetString(*ConfigSectionName, TEXT("SandboxId"), PlatformConfig.SandboxId, GEngineIni)
119 Вызывает GConfig->GetString(*ConfigSectionName, TEXT("DeploymentId"), PlatformConfig.DeploymentId, GEngineIni)
120 Вызывает GConfig->GetString(*ConfigSectionName, TEXT("ClientId"), PlatformConfig.ClientId, GEngineIni)
121 Вызывает GConfig->GetString(*ConfigSectionName, TEXT("ClientSecret"), PlatformConfig.ClientSecret, GEngineIni)
123 Вызывает GConfig->GetString(*ConfigSectionName, TEXT("ClientEncryptionKey"), PlatformConfig.EncryptionKey, GEngineIni)
125 Объявляет — const FString CacheDirBase = SDKManager->GetCacheDirBase();
126 Записывает в PlatformConfig.CacheDirectory значение CacheDirBase.IsEmpty() ? FString() : CacheDirBase / TEXT("OnlineServicesEOS")
128 Записывает в PlatformConfig.bIsServer значение IsRunningDedicatedServer() ? EOS_TRUE : EOS_FALSE
129 Если (!IsRunningGame())
131   Записывает в PlatformConfig.bLoadingInEditor значение true
133 Иначе
135   Записывает в PlatformConfig.bWindowsEnableOverlayD3D9 значение true
136   Записывает в PlatformConfig.bWindowsEnableOverlayD3D10 значение true
137   Записывает в PlatformConfig.bWindowsEnableOverlayOpenGL значение true
142 Объявляет — FString SandboxIdOverride;
144 Объявляет — bool bHasSandboxIdOverride = FParse::Value(FCommandLine::Get(), TEXT("EpicSandboxId="), SandboxIdOverride);
146 Обновляет bHasSandboxIdOverride операцией |= с FParse::Value(FCommandLine::Get(), TEXT("EpicSandboxIdOverride="), SandboxIdOverride)
148 Если (bHasSandboxIdOverride)
150   Записывает в PlatformConfig.SandboxId значение SandboxIdOverride
153 Объявляет — FString DeploymentIdOverride;
155 Объявляет — bool bHasDeploymentIdOverride = FParse::Value(FCommandLine::Get(), TEXT("EpicDeploymentId="), DeploymentIdOverride);
157 Обновляет bHasDeploymentIdOverride операцией |= с FParse::Value(FCommandLine::Get(), TEXT("EpicDeploymentIdOverride="), DeploymentIdOverride)
159 Если (bHasDeploymentIdOverride)
161   Записывает в PlatformConfig.DeploymentId значение DeploymentIdOverride
164 Если (!SDKManager->AddPlatformConfig(PlatformConfig))
166   Возвращает FString()
169 Возвращает ConfigSectionName
```

<a id="sym-548452"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::Get

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.h, строка 23 · prototype

```
FOnlineServicesEpicCommonPlatformFactory & UE::Online::FOnlineServicesEpicCommonPlatformFactory::Get()
```

[Разбор связанной реализации](symbols-0549.md#sym-548448)

Комментарий исходника

```
Get the platform factory
@return the platform factory singleton
```

<a id="sym-548453"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::TearDown

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.h, строка 27 · prototype

```
void UE::Online::FOnlineServicesEpicCommonPlatformFactory::TearDown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548449)

Комментарий исходника

```
Tear down the singleton instance. This only cleans up the singleton and has no impact on any platform handles created by this (aside from DefaultEOSPlatformHandle's ref count decreasing).
```

<a id="sym-548454"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::CreatePlatform

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.h, строка 36 · prototype

```
IEOSPlatformHandlePtr UE::Online::FOnlineServicesEpicCommonPlatformFactory::CreatePlatform(FName InstanceName,FName InstanceConfigName)
```

[Разбор связанной реализации](symbols-0549.md#sym-548450)

Комментарий исходника

```
Create a new platform instance for the given Instance/Config pair.
Note If InstanceConfigName = NAME_None, this will attempt to resolve a config to use from various sources, including OnlineServices config, and EOSSDKManager cached configs.
@param InstanceName the "instance", typically a WorldContextHandle
@param InstanceConfigName the named EOS platform config to use
@return a new platform, or null on failure
```

<a id="sym-548455"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::FOnlineServicesEpicCommonPlatformFactory

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.h, строка 39 · prototype

```
UE::Online::FOnlineServicesEpicCommonPlatformFactory::FOnlineServicesEpicCommonPlatformFactory()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548456"></a>

## UE::Online::FOnlineServicesEpicCommonPlatformFactory::LoadEOSPlatformConfig

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Private/Online/OnlineServicesEpicCommonPlatformFactory.h, строка 41 · prototype

```
FString UE::Online::FOnlineServicesEpicCommonPlatformFactory::LoadEOSPlatformConfig(IEOSSDKManager * const SDKManager)
```

[Разбор связанной реализации](symbols-0549.md#sym-548451)

<a id="sym-548457"></a>

## UE::Online::ENUM_CLASS_FLAGS

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 23 · prototype

```
UE::Online::ENUM_CLASS_FLAGS(EEOSAuthTranslationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-548458"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 40 · prototype

```
UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon(const FEOSAuthLoginOptionsCommon &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-548459"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::operator =

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 41 · prototype

```
FEOSAuthLoginOptionsCommon & UE::Online::FEOSAuthLoginOptionsCommon::operator =(const FEOSAuthLoginOptionsCommon &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-548460"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 42 · prototype

```
UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon(FEOSAuthLoginOptionsCommon &&)
```

[Разбор связанной реализации](symbols-0549.md#sym-548414)

<a id="sym-548461"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::operator =

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 43 · prototype

```
FEOSAuthLoginOptionsCommon & UE::Online::FEOSAuthLoginOptionsCommon::operator =(FEOSAuthLoginOptionsCommon &&)
```

[Разбор связанной реализации](symbols-0549.md#sym-548415)

<a id="sym-548462"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::GetLinkAccountFlags

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 45 · function

```
EOS_ELinkAccountFlags UE::Online::FEOSAuthLoginOptionsCommon::GetLinkAccountFlags() const
```

AST · строки 45–45

```
45 Возвращает LinkAccountFlags
```

<a id="sym-548463"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 48 · prototype

```
UE::Online::FEOSAuthLoginOptionsCommon::FEOSAuthLoginOptionsCommon()
```

[Разбор связанной реализации](symbols-0549.md#sym-548416)

<a id="sym-548464"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::GetLoginTranslatorTraits

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 50 · prototype

```
const FEOSAuthTranslationTraits * UE::Online::FEOSAuthLoginOptionsCommon::GetLoginTranslatorTraits(FName Name)
```

[Разбор связанной реализации](symbols-0549.md#sym-548412)

<a id="sym-548465"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::GetExternalAuthTranslationTraits

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 51 · prototype

```
const FEOSExternalAuthTranslationTraits * UE::Online::FEOSAuthLoginOptionsCommon::GetExternalAuthTranslationTraits(FName ExternalAuthType)
```

[Разбор связанной реализации](symbols-0549.md#sym-548413)

<a id="sym-548466"></a>

## UE::Online::FEOSAuthLoginOptionsCommon::InitSystemAuthCredentialOptions

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EOSAuthLoginOptionsCommon.h, строка 53 · function

```
bool UE::Online::FEOSAuthLoginOptionsCommon::InitSystemAuthCredentialOptions(FEOSAuthLoginOptionsCommon & Options)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-548467"></a>

## UE::Online::IEpicAccountIdResolver::ResolveAccountId

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicAccountIdResolver.h, строка 17 · prototype

```
TFuture<FAccountId> UE::Online::IEpicAccountIdResolver::ResolveAccountId(const FAccountId LocalAccountId,const EOS_EpicAccountId EpicAccountId)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548468"></a>

## UE::Online::IEpicAccountIdResolver::ResolveAccountIds

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicAccountIdResolver.h, строка 18 · prototype

```
TFuture<TArray<FAccountId>> UE::Online::IEpicAccountIdResolver::ResolveAccountIds(const FAccountId LocalAccountId,const TArray<EOS_EpicAccountId> & EpicAccountIds)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548469"></a>

## UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicAccountIdResolver.h, строка 20 · prototype

```
TFunction<TFuture<FAccountId> (class FOnlineAsyncOp & InAsyncOp,const EOS_EpicAccountId EpicAccountId)> UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdFn()
```

[Разбор связанной реализации](symbols-0549.md#sym-548417)

<a id="sym-548470"></a>

## UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdsFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicAccountIdResolver.h, строка 21 · prototype

```
TFunction<TFuture<TArray<FAccountId>> (class FOnlineAsyncOp & InAsyncOp,const TArray<EOS_EpicAccountId> & EpicAccountIds)> UE::Online::IEpicAccountIdResolver::ResolveEpicAccountIdsFn()
```

[Разбор связанной реализации](symbols-0549.md#sym-548419)

<a id="sym-548471"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveAccountId

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicProductUserIdResolver.h, строка 17 · prototype

```
TFuture<FAccountId> UE::Online::IEpicProductUserIdResolver::ResolveAccountId(const FAccountId LocalAccountId,const EOS_ProductUserId ProductUserId)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548472"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveAccountIds

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicProductUserIdResolver.h, строка 18 · prototype

```
TFuture<TArray<FAccountId>> UE::Online::IEpicProductUserIdResolver::ResolveAccountIds(const FAccountId LocalAccountId,const TArray<EOS_ProductUserId> & ProductUserIds)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-548473"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicProductUserIdResolver.h, строка 20 · prototype

```
TFunction<TFuture<FAccountId> (class FOnlineAsyncOp & InAsyncOp,const EOS_ProductUserId ProductUserId)> UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdFn()
```

[Разбор связанной реализации](symbols-0549.md#sym-548421)

<a id="sym-548474"></a>

## UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdsFn

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/EpicProductUserIdResolver.h, строка 21 · prototype

```
TFunction<TFuture<TArray<FAccountId>> (class FOnlineAsyncOp & InAsyncOp,const TArray<EOS_ProductUserId> & ProductUserIds)> UE::Online::IEpicProductUserIdResolver::ResolveProductUserIdsFn()
```

[Разбор связанной реализации](symbols-0549.md#sym-548423)

<a id="sym-548475"></a>

## UE::Online::Errors::MapCommonEOSError

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineErrorEpicCommon.h, строка 21 · prototype

```
FOnlineError UE::Online::Errors::MapCommonEOSError(FOnlineError && Error,EOS_EResult Result)
```

[Разбор связанной реализации](symbols-0549.md#sym-548433)

<a id="sym-548476"></a>

## UE::Online::Errors::ErrorCodeFromEOSResult

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineErrorEpicCommon.h, строка 22 · prototype

```
ErrorCodeType UE::Online::Errors::ErrorCodeFromEOSResult(EOS_EResult Result)
```

[Разбор связанной реализации](symbols-0549.md#sym-548434)

<a id="sym-548477"></a>

## UE::Online::Errors::FromEOSResult

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineErrorEpicCommon.h, строка 23 · prototype

```
FOnlineError UE::Online::Errors::FromEOSResult(EOS_EResult Result,FErrorMapperEosFn && MapperFn=& MapCommonEOSError)
```

[Разбор связанной реализации](symbols-0549.md#sym-548435)

<a id="sym-548478"></a>

## operator ==

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineErrorEpicCommon.h, строка 28 · function

```
bool operator ==(const UE::Online::FOnlineError & OnlineError,EOS_EResult EosResult)
```

AST · строки 28–31

```
30 Возвращает OnlineError == UE::Online::Errors::ErrorCodeFromEOSResult(EosResult)
```

<a id="sym-548479"></a>

## operator ==

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineErrorEpicCommon.h, строка 33 · function

```
bool operator ==(EOS_EResult EosResult,const UE::Online::FOnlineError & OnlineError)
```

Результат определяет оператор == для левого операнда OnlineError и правого операнда EosResult.

AST · строки 33–36

```
35 Возвращает OnlineError == EosResult
```

<a id="sym-548480"></a>

## operator !=

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineErrorEpicCommon.h, строка 38 · function

```
bool operator !=(const UE::Online::FOnlineError & OnlineError,EOS_EResult EosResult)
```

AST · строки 38–41

```
40 Возвращает !(OnlineError == EosResult)
```

<a id="sym-548481"></a>

## operator !=

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineErrorEpicCommon.h, строка 43 · function

```
bool operator !=(EOS_EResult EosResult,const UE::Online::FOnlineError & OnlineError)
```

Результат определяет оператор != для левого операнда OnlineError и правого операнда EosResult.

AST · строки 43–46

```
45 Возвращает OnlineError != EosResult
```

<a id="sym-548482"></a>

## UE::Online::FOnlineServicesEpicCommon::FOnlineServicesEpicCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 23 · prototype

```
UE_API UE::Online::FOnlineServicesEpicCommon::FOnlineServicesEpicCommon(const FString & InServiceConfigName,FName InInstanceName,FName InInstanceConfigName)
```

[Разбор связанной реализации](symbols-0549.md#sym-548436)

<a id="sym-548483"></a>

## UE::Online::FOnlineServicesEpicCommon::~FOnlineServicesEpicCommon

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 24 · prototype

```
UE::Online::FOnlineServicesEpicCommon::~FOnlineServicesEpicCommon()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548484"></a>

## UE::Online::FOnlineServicesEpicCommon::PreInit

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 26 · prototype

```
UE_API bool UE::Online::FOnlineServicesEpicCommon::PreInit()
```

[Разбор связанной реализации](symbols-0549.md#sym-548437)

<a id="sym-548485"></a>

## UE::Online::FOnlineServicesEpicCommon::UpdateConfig

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 27 · prototype

```
UE_API void UE::Online::FOnlineServicesEpicCommon::UpdateConfig()
```

[Разбор связанной реализации](symbols-0549.md#sym-548438)

<a id="sym-548486"></a>

## UE::Online::FOnlineServicesEpicCommon::GetEOSPlatformHandle

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 29 · function

```
IEOSPlatformHandlePtr UE::Online::FOnlineServicesEpicCommon::GetEOSPlatformHandle() const
```

AST · строки 29–29

```
29 Возвращает EOSPlatformHandle
```

<a id="sym-548487"></a>

## UE::Online::FOnlineServicesEpicCommon::AddEOSSDKFastTick

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 32 · prototype

```
UE_API void UE::Online::FOnlineServicesEpicCommon::AddEOSSDKFastTick(FOnlineAsyncOp & InAsyncOp)
```

[Разбор связанной реализации](symbols-0549.md#sym-548439)

Комментарий исходника

```
Enable EOSSDK to tick as fast as it can while this operation is outstanding. Expected usage is to call this before calling an SDK function.
```

<a id="sym-548488"></a>

## UE::Online::FOnlineServicesEpicCommon::RemoveEOSSDKFastTick

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 34 · prototype

```
UE_API void UE::Online::FOnlineServicesEpicCommon::RemoveEOSSDKFastTick(FOnlineAsyncOp & InAsyncOp)
```

[Разбор связанной реализации](symbols-0549.md#sym-548440)

Комментарий исходника

```
Remove fast ticking of EOSSDK for an operation. Expected usage is to call this after an SDK function's completion delegate triggers. If this is not called, the fast tick will be removed when the operation destructs.
```

<a id="sym-548489"></a>

## UE::Online::FOnlineServicesEpicCommon::WarnIfEncryptionKeyMissing

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 37 · prototype

```
UE_API void UE::Online::FOnlineServicesEpicCommon::WarnIfEncryptionKeyMissing(const FString & InterfaceName) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548441)

<a id="sym-548490"></a>

## UE::Online::FOnlineServicesEpicCommon::FlushTick

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 39 · prototype

```
UE_API void UE::Online::FOnlineServicesEpicCommon::FlushTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0549.md#sym-548442)

<a id="sym-548491"></a>

## UE::Online::EOnlinePlatformType_To_EOS_OnlinePlatformType

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 46 · prototype

```
UE_API EOS_OnlinePlatformType UE::Online::EOnlinePlatformType_To_EOS_OnlinePlatformType(const EOnlinePlatformType & InType)
```

[Разбор связанной реализации](symbols-0549.md#sym-548443)

<a id="sym-548492"></a>

## UE::Online::EOS_OnlinePlatformType_To_EOnlinePlatformType

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommon.h, строка 47 · prototype

```
UE_API EOnlinePlatformType UE::Online::EOS_OnlinePlatformType_To_EOnlinePlatformType(const EOS_OnlinePlatformType & InType)
```

[Разбор связанной реализации](symbols-0549.md#sym-548444)

<a id="sym-548493"></a>

## UE::Online::FOnlineServicesEpicCommonModule::StartupModule

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommonModule.h, строка 13 · prototype

```
void UE::Online::FOnlineServicesEpicCommonModule::StartupModule()
```

[Разбор связанной реализации](symbols-0549.md#sym-548445)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-548494"></a>

## UE::Online::FOnlineServicesEpicCommonModule::ShutdownModule

Plugins/Online/OnlineServicesEpicCommon/Source/OnlineServicesEpicCommon/Public/Online/OnlineServicesEpicCommonModule.h, строка 14 · prototype

```
void UE::Online::FOnlineServicesEpicCommonModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0549.md#sym-548446)

<a id="sym-548495"></a>

## UE::Online::FAchievementsNull::FAchievementsNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 11 · function

```
UE::Online::FAchievementsNull::FAchievementsNull(FOnlineServicesNull & InOwningSubsystem)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwningSubsystem)
13 Пустое тело функции.
```

<a id="sym-548496"></a>

## UE::Online::FAchievementsNull::UpdateConfig

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 16 · function

```
void UE::Online::FAchievementsNull::UpdateConfig()
```

AST · строки 16–20

```
18 Вызывает Super::UpdateConfig()
19 Вызывает TOnlineComponent::LoadConfig(Config)
```

<a id="sym-548497"></a>

## UE::Online::FAchievementsNull::QueryAchievementDefinitions

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 22 · function

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsNull::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

AST · строки 22–36

```
24 Объявляет — TOnlineAsyncOpRef<FQueryAchievementDefinitions> Op = GetOp<FQueryAchievementDefinitions>(MoveTemp(Params));
26 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
28   Вызывает Op->SetError(Errors::InvalidUser())
29   Возвращает Op->GetHandle()
32 Записывает в bAchievementDefinitionsQueried значение true
34 Вызывает Op->SetResult({})
35 Возвращает Op->GetHandle()
```

<a id="sym-548498"></a>

## UE::Online::FAchievementsNull::GetAchievementIds

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 38 · function

```
TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsNull::GetAchievementIds(FGetAchievementIds::Params && Params)
```

AST · строки 38–57

```
40 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
42   Возвращает TOnlineResult<FGetAchievementIds>(Errors::InvalidUser())
45 Если (!bAchievementDefinitionsQueried)
48   Возвращает TOnlineResult<FGetAchievementIds>(Errors::InvalidState())
51 Объявляет — FGetAchievementIds::Result Result;
52 Перебор — for(const FAchievementDefinition& Definition : Config.AchievementDefinitions)
54   Вызывает Result.AchievementIds.Emplace(Definition.AchievementId)
56 Возвращает TOnlineResult<FGetAchievementIds>(MoveTemp(Result))
```

<a id="sym-548499"></a>

## UE::Online::FAchievementsNull::GetAchievementDefinition

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 59 · function

```
TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsNull::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

AST · строки 59–79

```
61 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
63   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::InvalidUser())
66 Если (!bAchievementDefinitionsQueried)
69   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::InvalidState())
72 Объявляет — const FAchievementDefinition* AchievementDefinition = FindAchievementDefinition(Params.AchievementId);
73 Если (!AchievementDefinition)
75   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::NotFound())
78 Возвращает TOnlineResult<FGetAchievementDefinition>({ *AchievementDefinition })
```

<a id="sym-548500"></a>

## UE::Online::FAchievementsNull::QueryAchievementStates

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 81 · function

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsNull::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

AST · строки 81–113

```
83 Объявляет — TOnlineAsyncOpRef<FQueryAchievementStates> Op = GetOp<FQueryAchievementStates>(MoveTemp(Params));
85 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
87   Вызывает Op->SetError(Errors::InvalidUser())
88   Возвращает Op->GetHandle()
91 Если (!bAchievementDefinitionsQueried)
94   Вызывает Op->SetError(Errors::InvalidState())
95   Возвращает Op->GetHandle()
98 Если (!AchievementStates.Contains(Op->GetParams().LocalAccountId))
100   Объявляет — FAchievementStateMap& LocalUserAchievementStates = AchievementStates.Emplace(Op->GetParams().LocalAccountId);
101   Перебор — for (const FAchievementDefinition& AchievementDefinition: Config.AchievementDefinitions)
103     Объявляет — FAchievementState& AchievementState = LocalUserAchievementStates.Emplace(AchievementDefinition.AchievementId);
104     Записывает в AchievementState.AchievementId значение AchievementDefinition.AchievementId
108 Вызывает Op->SetResult({})
110 Вызывает OnAchievementStatesQueried(Op->GetParams().LocalAccountId)
112 Возвращает Op->GetHandle()
```

<a id="sym-548501"></a>

## UE::Online::FAchievementsNull::GetAchievementState

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 115 · function

```
TOnlineResult<FGetAchievementState> UE::Online::FAchievementsNull::GetAchievementState(FGetAchievementState::Params && Params) const
```

AST · строки 115–136

```
117 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
119   Возвращает TOnlineResult<FGetAchievementState>(Errors::InvalidUser())
122 Объявляет — const FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId);
123 Если (!LocalUserAchievementStates)
126   Возвращает TOnlineResult<FGetAchievementState>(Errors::InvalidState())
129 Объявляет — const FAchievementState* AchievementState = LocalUserAchievementStates->Find(Params.AchievementId);
130 Если (!AchievementState)
132   Возвращает TOnlineResult<FGetAchievementState>(Errors::NotFound())
135 Возвращает TOnlineResult<FGetAchievementState>({*AchievementState})
```

<a id="sym-548502"></a>

## UE::Online::FAchievementsNull::UnlockAchievements

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 138 · function

```
TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::FAchievementsNull::UnlockAchievements(FUnlockAchievements::Params && Params)
```

AST · строки 138–196

```
140 Объявляет — TOnlineAsyncOpRef<FUnlockAchievements> Op = GetOp<FUnlockAchievements>(MoveTemp(Params));
142 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
144   Вызывает Op->SetError(Errors::InvalidUser())
145   Возвращает Op->GetHandle()
148 Если (Op->GetParams().AchievementIds.IsEmpty())
150   Вызывает Op->SetError(Errors::InvalidParams())
151   Возвращает Op->GetHandle()
154 Объявляет — FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Op->GetParams().LocalAccountId);
155 Если (!LocalUserAchievementStates)
158   Вызывает Op->SetError(Errors::InvalidState())
159   Возвращает Op->GetHandle()
162 Перебор — for (const FString& AchievementId : Op->GetParams().AchievementIds)
164   Объявляет — const FAchievementState* AchievementState = LocalUserAchievementStates->Find(AchievementId);
165   Если (!AchievementState)
167     Вызывает Op->SetError(Errors::NotFound())
168     Возвращает Op->GetHandle()
170   Если (FMath::IsNearlyEqual(AchievementState->Progress, 1.0f))
172     Вызывает Op->SetError(Errors::Achievements::AlreadyUnlocked())
173     Возвращает Op->GetHandle()
177 Объявляет — FDateTime UtcNow = FDateTime::UtcNow();
179 Перебор — for (const FString& AchievementId : Op->GetParams().AchievementIds)
181   Объявляет — FAchievementState* AchievementState = LocalUserAchievementStates->Find(AchievementId);
182   Если (ensure(AchievementState))
184     Записывает в AchievementState->Progress значение 1.0f
185     Записывает в AchievementState->UnlockTime значение UtcNow
189 Объявляет — FAchievementStateUpdated AchievementStateUpdated;
190 Записывает в AchievementStateUpdated.LocalAccountId значение Op->GetParams().LocalAccountId
191 Записывает в AchievementStateUpdated.AchievementIds значение Op->GetParams().AchievementIds
192 Вызывает OnAchievementStateUpdatedEvent.Broadcast(AchievementStateUpdated)
194 Вызывает Op->SetResult({})
195 Возвращает Op->GetHandle()
```

<a id="sym-548503"></a>

## UE::Online::FAchievementsNull::DisplayAchievementUI

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 198 · function

```
TOnlineResult<FDisplayAchievementUI> UE::Online::FAchievementsNull::DisplayAchievementUI(FDisplayAchievementUI::Params && Params)
```

AST · строки 198–226

```
200 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
202   Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::InvalidUser())
205 Объявляет — const FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId);
206 Если (!LocalUserAchievementStates)
209   Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::InvalidState())
214 Объявляет — const FAchievementDefinition* AchievementDefinition = FindAchievementDefinition(Params.AchievementId);
215 Если (!AchievementDefinition)
217   Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::NotFound())
220 Объявляет — const FAchievementState& AchievementState = LocalUserAchievementStates->FindChecked(Params.AchievementId);
221 Вызывает UE_LOGF(LogOnlineServices, Display, "AchievementsNull: DisplayAchievementUI LocalAccountId=[%ls]", *ToLogString(Params.LocalAccountId))
222 Вызывает UE_LOGF(LogOnlineServices, Display, "AchievementsNull: DisplayAchievementUI AchievementDefinition=[%ls]", *ToLogString(*AchievementDefinition))
223 Вызывает UE_LOGF(LogOnlineServices, Display, "AchievementsNull: DisplayAchievementUI AchievementState=[%ls]", *ToLogString(AchievementState))
225 Возвращает TOnlineResult<FDisplayAchievementUI>(FDisplayAchievementUI::Result())
```

<a id="sym-548504"></a>

## UE::Online::FAchievementsNull::FindAchievementDefinition

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 228 · function

```
const FAchievementDefinition * UE::Online::FAchievementsNull::FindAchievementDefinition(const FString & AchievementId) const
```

AST · строки 228–231

```
230 Возвращает Config.AchievementDefinitions.FindByPredicate([&AchievementId](const FAchievementDefinition& Def) { return Def.AchievementId == AchievementId; })
```

<a id="sym-548505"></a>

## UE::Online::FAchievementsNull::FindAchievementDefinition::__anon41e60bc30102

Plugins/Online/OnlineServicesNull/Source/Private/Online/AchievementsNull.cpp, строка 230 · function

```
UE::Online::FAchievementsNull::FindAchievementDefinition::__anon41e60bc30102(const FAchievementDefinition& Def)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [&AchievementId]
230 Возвращает Def.AchievementId == AchievementId
```

<a id="sym-548506"></a>

## UE::Online::__anon99dd26190111::GenerateRandomUserId

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 36 · function

```
FString UE::Online::__anon99dd26190111::GenerateRandomUserId(const FAuthNullConfig & Config,FPlatformUserId PlatformUserId)
```

AST · строки 36–72

```
38 Объявляет — FString HostName;
39 Если (ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM))
41   Если (!SocketSubsystem->GetHostName(HostName))
44     Объявляет — bool bCanBindAll;
45     Объявляет — TSharedPtr<class FInternetAddr> Addr = SocketSubsystem->GetLocalHostAddr(*GLog, bCanBindAll);
46     Записывает в HostName значение Addr->ToString(false)
50 Объявляет — bool bUseStableNullId = Config.bForceStableNullId;
51 Объявляет — FString UserSuffix;
53 Если (Config.bAddUserNumToNullId)
55   Записывает в UserSuffix значение FString::Printf(TEXT("-%d"), PlatformUserId.GetInternalId())
58 Если (FPlatformProcess::IsFirstInstance() && !GIsEditor)
61   Записывает в bUseStableNullId значение true
64 Если (bUseStableNullId)
67   Возвращает FString::Printf(TEXT("OSSV2-%s-%s%s"), *HostName, *FPlatformMisc::GetLoginId().ToUpper(), *UserSuffix)
71 Возвращает FString::Printf(TEXT("OSSV2-%s-%s%s"), *HostName, *FGuid::NewGuid().ToString(), *UserSuffix)
```

<a id="sym-548507"></a>

## UE::Online::__anon99dd26190111::CreateAccountInfo

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 74 · function

```
TSharedRef<FAccountInfoNull> UE::Online::__anon99dd26190111::CreateAccountInfo(const FAuthNullConfig & Config,FPlatformUserId PlatformUserId)
```

AST · строки 74–83

```
76 Объявляет — const FString DisplayId = GenerateRandomUserId(Config, PlatformUserId);
77 Возвращает MakeShared<FAccountInfoNull>(FAccountInfoNull{ { FOnlineAccountIdRegistryNull::Get().FindOrAddAccountId(DisplayId), PlatformUserId, ELoginStatus::LoggedIn, { { AccountAttributeData::DisplayName, DisplayId } } } })
```

<a id="sym-548508"></a>

## UE::Online::FAccountInfoRegistryNULL::Find

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 87 · function

```
TSharedPtr<FAccountInfoNull> UE::Online::FAccountInfoRegistryNULL::Find(FPlatformUserId PlatformUserId) const
```

AST · строки 87–90

```
89 Возвращает StaticCastSharedPtr<FAccountInfoNull>(Super::Find(PlatformUserId))
```

<a id="sym-548509"></a>

## UE::Online::FAccountInfoRegistryNULL::Find

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 92 · function

```
TSharedPtr<FAccountInfoNull> UE::Online::FAccountInfoRegistryNULL::Find(FAccountId AccountId) const
```

AST · строки 92–95

```
94 Возвращает StaticCastSharedPtr<FAccountInfoNull>(Super::Find(AccountId))
```

<a id="sym-548510"></a>

## UE::Online::FAccountInfoRegistryNULL::Register

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 97 · function

```
void UE::Online::FAccountInfoRegistryNULL::Register(const TSharedRef<FAccountInfoNull> & AccountInfoNULL)
```

AST · строки 97–101

```
99 Объявляет — FWriteScopeLock Lock(IndexLock);
100 Вызывает DoRegister(AccountInfoNULL)
```

<a id="sym-548511"></a>

## UE::Online::FAccountInfoRegistryNULL::Unregister

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 103 · function

```
void UE::Online::FAccountInfoRegistryNULL::Unregister(FAccountId AccountId)
```

AST · строки 103–114

```
105 Если (TSharedPtr<FAccountInfoNull> AccountInfoNULL = Find(AccountId))
107   Объявляет — FWriteScopeLock Lock(IndexLock);
108   Вызывает DoUnregister(AccountInfoNULL.ToSharedRef())
110 Иначе
112   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAccountInfoRegistryNULL::Unregister] Failed to find account [%ls].", *ToLogString(AccountId))
```

<a id="sym-548512"></a>

## UE::Online::FAuthNull::FAuthNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 116 · function

```
UE::Online::FAuthNull::FAuthNull(FOnlineServicesNull & InServices)
```

AST · строки 116–119

```
117 Инициализирует — : FAuthCommon(InServices)
118 Пустое тело функции.
```

<a id="sym-548513"></a>

## UE::Online::FAuthNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 121 · function

```
void UE::Online::FAuthNull::Initialize()
```

AST · строки 121–125

```
123 Вызывает FAuthCommon::Initialize()
124 Вызывает InitializeUsers()
```

<a id="sym-548514"></a>

## UE::Online::FAuthNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 127 · function

```
void UE::Online::FAuthNull::PreShutdown()
```

AST · строки 127–131

```
129 Вызывает FAuthCommon::PreShutdown()
130 Вызывает UninitializeUsers()
```

<a id="sym-548515"></a>

## UE::Online::FAuthNull::GetAccountInfoRegistry

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 133 · function

```
const FAccountInfoRegistry & UE::Online::FAuthNull::GetAccountInfoRegistry() const
```

Границы Ctags · строки 133–136

```
135 Возвращает AccountInfoRegistryNULL
```

<a id="sym-548516"></a>

## UE::Online::FAuthNull::InitializeUsers

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 138 · function

```
void UE::Online::FAuthNull::InitializeUsers()
```

AST · строки 138–155

```
140 Объявляет — FAuthNullConfig AuthNullConfig;
141 Вызывает LoadConfig(AuthNullConfig)
143 Ветка препроцессора — #if WITH_APPLICATION_CORE // for IPlatformInputDeviceMapper
145   Объявляет — TArray<FPlatformUserId> Users;
146   Вызывает IPlatformInputDeviceMapper::Get().GetAllActiveUsers(Users)
147   Вызывает Algo::ForEach(Users, [&](FPlatformUserId PlatformUserId) { AccountInfoRegistryNULL.Register(CreateAccountInfo(AuthNullConfig, PlatformUserId)); })
153   Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().AddRaw(this, &FAuthNull::OnInputDeviceConnectionChange)
```

<a id="sym-548517"></a>

## UE::Online::FAuthNull::InitializeUsers::__anon99dd26190202

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 148 · function

```
UE::Online::FAuthNull::InitializeUsers::__anon99dd26190202(FPlatformUserId PlatformUserId)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [&]
149 Вызывает AccountInfoRegistryNULL.Register(CreateAccountInfo(AuthNullConfig, PlatformUserId))
```

<a id="sym-548518"></a>

## UE::Online::FAuthNull::UninitializeUsers

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 157 · function

```
void UE::Online::FAuthNull::UninitializeUsers()
```

AST · строки 157–162

```
159 Ветка препроцессора — #if WITH_APPLICATION_CORE // for IPlatformInputDeviceMapper
160   Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().RemoveAll(this)
```

<a id="sym-548519"></a>

## UE::Online::FAuthNull::OnInputDeviceConnectionChange

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 164 · function

```
void UE::Online::FAuthNull::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

AST · строки 164–176

```
167 Если (NewConnectionState == EInputDeviceConnectionState::Connected && PlatformUserId != PLATFORMUSERID_NONE && !AccountInfoRegistryNULL.Find(PlatformUserId))
169   Объявляет — FAuthNullConfig AuthNullConfig;
170   Вызывает LoadConfig(AuthNullConfig)
172   Объявляет — TSharedRef<FAccountInfoNull> AccountInfo = CreateAccountInfo(AuthNullConfig, PlatformUserId);
173   Вызывает AccountInfoRegistryNULL.Register(AccountInfo)
174   Вызывает OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfo, ELoginStatus::LoggedIn })
```

<a id="sym-548520"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FOnlineAccountIdRegistryNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 180 · function

```
UE::Online::FOnlineAccountIdRegistryNull::FOnlineAccountIdRegistryNull()
```

AST · строки 180–183

```
181 Инициализирует — : Registry(EOnlineServices::Null)
182 Пустое тело функции.
```

<a id="sym-548521"></a>

## UE::Online::FOnlineAccountIdRegistryNull::Get

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 185 · function

```
FOnlineAccountIdRegistryNull & UE::Online::FOnlineAccountIdRegistryNull::Get()
```

Границы Ctags · строки 185–189

```
187 Объявляет — static FOnlineAccountIdRegistryNull Instance;
188 Возвращает Instance
```

<a id="sym-548522"></a>

## UE::Online::FOnlineAccountIdRegistryNull::Find

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 191 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::Find(const FString & AccountId) const
```

Возвращает результат Registry.FindHandle с аргументами AccountId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает Registry.FindHandle(AccountId)
```

<a id="sym-548523"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FindOrAddAccountId

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 196 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::FindOrAddAccountId(const FString & AccountId)
```

Возвращает результат Registry.FindOrAddHandle с аргументами AccountId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Registry.FindOrAddHandle(AccountId)
```

<a id="sym-548524"></a>

## UE::Online::FOnlineAccountIdRegistryNull::ToString

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 201 · function

```
FString UE::Online::FOnlineAccountIdRegistryNull::ToString(const FAccountId & AccountId) const
```

AST · строки 201–214

```
203 Объявляет — FString Result;
204 Если (Registry.ValidateOnlineId(AccountId))
206   Записывает в Result значение Registry.FindIdValue(AccountId)
208 Иначе
210   Вызывает check(!AccountId.IsValid())
211   Записывает в Result значение TEXT("Invalid")
213 Возвращает Result
```

<a id="sym-548525"></a>

## UE::Online::FOnlineAccountIdRegistryNull::ToLogString

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 216 · function

```
FString UE::Online::FOnlineAccountIdRegistryNull::ToLogString(const FAccountId & AccountId) const
```

Возвращает результат ToString с аргументами AccountId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает ToString(AccountId)
```

<a id="sym-548526"></a>

## UE::Online::FOnlineAccountIdRegistryNull::ToReplicationData

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 221 · function

```
TArray<uint8> UE::Online::FOnlineAccountIdRegistryNull::ToReplicationData(const FAccountId & AccountId) const
```

AST с фрагментами · строки 221–232

```
223 Объявляет — TArray<uint8> ReplicationData;
224 Если (Registry.ValidateOnlineId(AccountId))
226   Объявляет — const FString& AccountIdString = Registry.FindIdValue(AccountId);
227   Вызывает ReplicationData.SetNumUninitialized(AccountIdString.Len())
228   Вызывает StringToBytes(AccountIdString, ReplicationData.GetData(), ReplicationData.Num())
229   Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "[FOnlineAccountIdRegistryNull::ToReplicationData] StringToBytes on [%ls] returned %d len", *AccountIdString, ReplicationData.Num())
231 Возвращает ReplicationData
```

<a id="sym-548527"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FromReplicationData

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 234 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::FromReplicationData(const TArray<uint8> & ReplicationData)
```

AST · строки 234–237

```
236 Возвращает FromStringData(BytesToString(ReplicationData.GetData(), ReplicationData.Num()))
```

<a id="sym-548528"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FromStringData

Plugins/Online/OnlineServicesNull/Source/Private/Online/AuthNull.cpp, строка 239 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::FromStringData(const FString & StringData)
```

AST · строки 239–246

```
241 Если (StringData.Len() > 0)
243   Возвращает FindOrAddAccountId(StringData)
245 Возвращает FAccountId()
```

<a id="sym-548529"></a>

## UE::Online::FFindLeaderboardDataByName::FFindLeaderboardDataByName

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 11 · function

```
UE::Online::FFindLeaderboardDataByName::FFindLeaderboardDataByName(const FString & InName)
```

AST · строки 11–14

```
12 Инициализирует — : Name(InName)
13 Пустое тело функции.
```

<a id="sym-548530"></a>

## UE::Online::FFindLeaderboardDataByName::operator ()

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 16 · function

```
bool UE::Online::FFindLeaderboardDataByName::operator ()(const FLeaderboardDataNull & LeaderboardData) const
```

Результат определяет оператор == для левого операнда LeaderboardData.Name и правого операнда Name.

AST · строки 16–19

```
18 Возвращает LeaderboardData.Name == Name
```

<a id="sym-548531"></a>

## UE::Online::FLeaderboardsNull::FLeaderboardsNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 24 · function

```
UE::Online::FLeaderboardsNull::FLeaderboardsNull(FOnlineServicesNull & InOwningSubsystem)
```

AST · строки 24–27

```
25 Инициализирует — : Super(InOwningSubsystem)
26 Пустое тело функции.
```

<a id="sym-548532"></a>

## UE::Online::Private::GetUpdatedScoreByLeaderboardDefinition

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 32 · function

```
uint64 UE::Online::Private::GetUpdatedScoreByLeaderboardDefinition(FLeaderboardDefinition * LeaderboardDefinition,uint64 OldScore,uint64 NewScore)
```

AST · строки 32–50

```
34 Выбор ветви — switch (LeaderboardDefinition->UpdateMethod)
36   Ветка ELeaderboardUpdateMethod::KeepBest
37     Выбор ветви — switch (LeaderboardDefinition->OrderMethod)
39       Ветка ELeaderboardOrderMethod::Descending
40         Возвращает FMath::Max(NewScore, OldScore)
41       Ветка ELeaderboardOrderMethod::Ascending
42         Возвращает FMath::Min(NewScore, OldScore)
43       Ветка default
43         Вызывает checkNoEntry()
44         Возвращает NewScore
46   Ветка default
46     Вызывает checkNoEntry()
47   Ветка ELeaderboardUpdateMethod::Force
48     Возвращает NewScore
```

<a id="sym-548533"></a>

## UE::Online::FLeaderboardsNull::WriteLeaderboardScores

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 54 · function

```
TOnlineAsyncOpHandle<FWriteLeaderboardScores> UE::Online::FLeaderboardsNull::WriteLeaderboardScores(FWriteLeaderboardScores::Params && Params)
```

AST · строки 54–142

```
56 Объявляет — TOnlineAsyncOpRef<FWriteLeaderboardScores> Op = GetOp<FWriteLeaderboardScores>(MoveTemp(Params));
58 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
60   Вызывает Op->SetError(Errors::InvalidUser())
61   Возвращает Op->GetHandle()
64 Вызывает Op->Then([this](TOnlineAsyncOp<FWriteLeaderboardScores>& InAsyncOp) mutable { FLeaderboardDefinition* LeaderboardDefinition = LeaderboardDefinitions.Find(InAsyncOp.GetParams().BoardName); if (!LeaderboardDefinition) { InAsyncOp.SetError(Errors::NotConfigured()); return; } FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName)); if (!LeaderboardData) { LeaderboardData = &LeaderboardsData.Emplace_GetRef(); LeaderboardData->Name = InAsyncOp.GetParams().BoardName; } TDoubleLinkedList<FUserScoreNull>& UserScoreList = LeaderboardData->UserScoreList; uint64 UpdatedScore = InAsyncOp.GetParams().Score; // Update score and remove from list TDoubleLinkedList<FUserScoreNull>::TDoubleLinkedListNode* CurrentNode = UserScoreList.GetHead(); while (CurrentNode) { const FUserScoreNull& UserScore = CurrentNode->GetValue(); if (UserScore.AccountId == InAsyncOp.GetParams().LocalAccountId) { UpdatedScore = Private::GetUpdatedScoreByLeaderboardDefinition(LeaderboardDefinition, UserScore.Score, InAsyncOp.GetParams().Score); UserScoreList.RemoveNode(CurrentNode); break; } CurrentNode = CurrentNode->GetNextNode(); } // Insert into list by order FUserScoreNull UserScoreToInsert; UserScoreToInsert.Score = UpdatedScore; UserScoreToInsert.AccountId = InAsyncOp.GetParams().LocalAccountId; bool bInserted = false; CurrentNode = UserScoreList.GetHead(); while (CurrentNode) { const FUserScoreNull& UserScore = CurrentNode->GetValue(); bool ShouldInsert = false; switch (LeaderboardDefinition->OrderMethod) { case ELeaderboardOrderMethod::Descending: ShouldInsert = UpdatedScore > UserScore.Score; break; case ELeaderboardOrderMethod::Ascending: ShouldInsert = UpdatedScore < UserScore.Score; break; default: checkNoEntry(); break; } if (ShouldInsert) { bInserted = true; UserScoreList.InsertNode(UserScoreToInsert, CurrentNode); break; } CurrentNode = CurrentNode->GetNextNode(); } if (!bInserted) { UserScoreList.AddTail(UserScoreToInsert); } InAsyncOp.SetResult({}); }) .Enqueue(GetSerialQueue())
141 Возвращает Op->GetHandle()
```

<a id="sym-548534"></a>

## UE::Online::FLeaderboardsNull::WriteLeaderboardScores::__anon79497a0f0102

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 65 · function

```
UE::Online::FLeaderboardsNull::WriteLeaderboardScores::__anon79497a0f0102(TOnlineAsyncOp<FWriteLeaderboardScores>& InAsyncOp)
```

Лямбда AST · строки 65–138

```
64 Захват лямбды — [this]
66 Объявляет — FLeaderboardDefinition* LeaderboardDefinition = LeaderboardDefinitions.Find(InAsyncOp.GetParams().BoardName);
67 Если (!LeaderboardDefinition)
69   Вызывает InAsyncOp.SetError(Errors::NotConfigured())
70   Завершает вызов без значения
73 Объявляет — FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName));
74 Если (!LeaderboardData)
76   Записывает в LeaderboardData значение &LeaderboardsData.Emplace_GetRef()
77   Записывает в LeaderboardData->Name значение InAsyncOp.GetParams().BoardName
80 Объявляет — TDoubleLinkedList<FUserScoreNull>& UserScoreList = LeaderboardData->UserScoreList;
82 Объявляет — uint64 UpdatedScore = InAsyncOp.GetParams().Score;
85 Объявляет — TDoubleLinkedList<FUserScoreNull>::TDoubleLinkedListNode* CurrentNode = UserScoreList.GetHead();
86 Цикл с условием — while (CurrentNode)
88   Объявляет — const FUserScoreNull& UserScore = CurrentNode->GetValue();
89   Если (UserScore.AccountId == InAsyncOp.GetParams().LocalAccountId)
91     Записывает в UpdatedScore значение Private::GetUpdatedScoreByLeaderboardDefinition(LeaderboardDefinition, UserScore.Score, InAsyncOp.GetParams().Score)
92     Вызывает UserScoreList.RemoveNode(CurrentNode)
93     Выходит из ближайшего цикла или switch — break;
96   Записывает в CurrentNode значение CurrentNode->GetNextNode()
100 Объявляет — FUserScoreNull UserScoreToInsert;
101 Записывает в UserScoreToInsert.Score значение UpdatedScore
102 Записывает в UserScoreToInsert.AccountId значение InAsyncOp.GetParams().LocalAccountId
104 Объявляет — bool bInserted = false;
105 Записывает в CurrentNode значение UserScoreList.GetHead()
106 Цикл с условием — while (CurrentNode)
108   Объявляет — const FUserScoreNull& UserScore = CurrentNode->GetValue();
110   Объявляет — bool ShouldInsert = false;
111   Выбор ветви — switch (LeaderboardDefinition->OrderMethod)
113     Ветка ELeaderboardOrderMethod::Descending
114       Записывает в ShouldInsert значение UpdatedScore > UserScore.Score
115       Выходит из ближайшего цикла или switch — break;
116     Ветка ELeaderboardOrderMethod::Ascending
117       Записывает в ShouldInsert значение UpdatedScore < UserScore.Score
118       Выходит из ближайшего цикла или switch — break;
119     Ветка default
119       Вызывает checkNoEntry()
120       Выходит из ближайшего цикла или switch — break;
122   Если (ShouldInsert)
124     Записывает в bInserted значение true
125     Вызывает UserScoreList.InsertNode(UserScoreToInsert, CurrentNode)
126     Выходит из ближайшего цикла или switch — break;
129   Записывает в CurrentNode значение CurrentNode->GetNextNode()
132 Если (!bInserted)
134   Вызывает UserScoreList.AddTail(UserScoreToInsert)
137 Вызывает InAsyncOp.SetResult({})
```

<a id="sym-548535"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesForUsers

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 144 · function

```
TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::FLeaderboardsNull::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

AST · строки 144–187

```
146 Объявляет — TOnlineAsyncOpRef<FReadEntriesForUsers> Op = GetOp<FReadEntriesForUsers>(MoveTemp(Params));
148 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
150   Вызывает Op->SetError(Errors::InvalidUser())
151   Возвращает Op->GetHandle()
154 Вызывает Op->Then([this](TOnlineAsyncOp<FReadEntriesForUsers>& InAsyncOp) mutable { FReadEntriesForUsers::Result Result; if (FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName))) { for (const FAccountId& AccountId : InAsyncOp.GetParams().AccountIds) { uint32 Index = 0; TDoubleLinkedList<FUserScoreNull>::TDoubleLinkedListNode* CurrentNode = LeaderboardData->UserScoreList.GetHead(); while (CurrentNode) { const FUserScoreNull& UserScore = CurrentNode->GetValue(); // When needed, use map/set instead of array for AccountIds in Params, to improve performance if (UserScore.AccountId == AccountId) { FLeaderboardEntry& LeaderboardEntry = Result.Entries.Emplace_GetRef(); LeaderboardEntry.AccountId = AccountId; LeaderboardEntry.Rank = Index; LeaderboardEntry.Score = UserScore.Score; break; } CurrentNode = CurrentNode->GetNextNode(); ++Index; } } } InAsyncOp.SetResult(MoveTemp(Result)); }) .Enqueue(GetSerialQueue())
186 Возвращает Op->GetHandle()
```

<a id="sym-548536"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesForUsers::__anon79497a0f0202

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 155 · function

```
UE::Online::FLeaderboardsNull::ReadEntriesForUsers::__anon79497a0f0202(TOnlineAsyncOp<FReadEntriesForUsers>& InAsyncOp)
```

Лямбда AST · строки 155–183

```
154 Захват лямбды — [this]
156 Объявляет — FReadEntriesForUsers::Result Result;
158 Если (FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName)))
160   Перебор — for (const FAccountId& AccountId : InAsyncOp.GetParams().AccountIds)
162     Объявляет — uint32 Index = 0;
163     Объявляет — TDoubleLinkedList<FUserScoreNull>::TDoubleLinkedListNode* CurrentNode = LeaderboardData->UserScoreList.GetHead();
164     Цикл с условием — while (CurrentNode)
166       Объявляет — const FUserScoreNull& UserScore = CurrentNode->GetValue();
168       Если (UserScore.AccountId == AccountId)
170         Объявляет — FLeaderboardEntry& LeaderboardEntry = Result.Entries.Emplace_GetRef();
171         Записывает в LeaderboardEntry.AccountId значение AccountId
172         Записывает в LeaderboardEntry.Rank значение Index
173         Записывает в LeaderboardEntry.Score значение UserScore.Score
174         Выходит из ближайшего цикла или switch — break;
176       Записывает в CurrentNode значение CurrentNode->GetNextNode()
177       Операция — ++Index
182 Вызывает InAsyncOp.SetResult(MoveTemp(Result))
```

<a id="sym-548537"></a>

## UE::Online::Private::ReadEntriesInRange

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 192 · function

```
void UE::Online::Private::ReadEntriesInRange(TDoubleLinkedList<FUserScoreNull> & UserScoreList,uint32 StartIndex,uint32 Limit,TArray<FLeaderboardEntry> & OutEntries)
```

AST · строки 192–213

```
194 Объявляет — uint32 Index = 0;
195 Объявляет — TDoubleLinkedList<FUserScoreNull>::TDoubleLinkedListNode* CurrentNode = UserScoreList.GetHead();
196 Цикл с условием — while (CurrentNode)
198   Если (Index >= StartIndex + Limit)
199     Выходит из ближайшего цикла или switch — break;
201   Если (Index >= StartIndex)
203     Объявляет — const FUserScoreNull& UserScore = CurrentNode->GetValue();
204     Объявляет — FLeaderboardEntry& LeaderboardEntry = OutEntries.Emplace_GetRef();
205     Записывает в LeaderboardEntry.AccountId значение UserScore.AccountId
206     Записывает в LeaderboardEntry.Rank значение Index
207     Записывает в LeaderboardEntry.Score значение UserScore.Score
210   Записывает в CurrentNode значение CurrentNode->GetNextNode()
211   Операция — ++Index
```

<a id="sym-548538"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesAroundRank

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 217 · function

```
TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::FLeaderboardsNull::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

AST · строки 217–247

```
219 Объявляет — TOnlineAsyncOpRef<FReadEntriesAroundRank> Op = GetOp<FReadEntriesAroundRank>(MoveTemp(Params));
221 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
223   Вызывает Op->SetError(Errors::InvalidUser())
224   Возвращает Op->GetHandle()
227 Если (Op->GetParams().Limit == 0)
229   Вызывает Op->SetError(Errors::InvalidParams())
230   Возвращает Op->GetHandle()
233 Вызывает Op->Then([this](TOnlineAsyncOp<FReadEntriesAroundRank>& InAsyncOp) { FReadEntriesAroundRank::Result Result; if (FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName))) { Private::ReadEntriesInRange(LeaderboardData->UserScoreList, InAsyncOp.GetParams().Rank, InAsyncOp.GetParams().Limit, Result.Entries); } InAsyncOp.SetResult(MoveTemp(Result)); }) .Enqueue(GetSerialQueue())
246 Возвращает Op->GetHandle()
```

<a id="sym-548539"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesAroundRank::__anon79497a0f0302

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 234 · function

```
UE::Online::FLeaderboardsNull::ReadEntriesAroundRank::__anon79497a0f0302(TOnlineAsyncOp<FReadEntriesAroundRank>& InAsyncOp)
```

Лямбда AST · строки 234–243

```
233 Захват лямбды — [this]
235 Объявляет — FReadEntriesAroundRank::Result Result;
237 Если (FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName)))
239   Вызывает Private::ReadEntriesInRange(LeaderboardData->UserScoreList, InAsyncOp.GetParams().Rank, InAsyncOp.GetParams().Limit, Result.Entries)
242 Вызывает InAsyncOp.SetResult(MoveTemp(Result))
```

<a id="sym-548540"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesAroundUser

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 249 · function

```
TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::FLeaderboardsNull::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

AST · строки 249–300

```
251 Объявляет — TOnlineAsyncOpRef<FReadEntriesAroundUser> Op = GetOp<FReadEntriesAroundUser>(MoveTemp(Params));
253 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
255   Вызывает Op->SetError(Errors::InvalidUser())
256   Возвращает Op->GetHandle()
259 Если (Op->GetParams().Limit == 0)
261   Вызывает Op->SetError(Errors::InvalidParams())
262   Возвращает Op->GetHandle()
265 Вызывает Op->Then([this](TOnlineAsyncOp<FReadEntriesAroundUser>& InAsyncOp) { FReadEntriesAroundUser::Result Result; if (FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName))) { bool FoundUser = false; uint32 UserRank = 0; TDoubleLinkedList<FUserScoreNull>::TDoubleLinkedListNode* CurrentNode = LeaderboardData->UserScoreList.GetHead(); while (CurrentNode) { const FUserScoreNull& UserScore = CurrentNode->GetValue(); if (UserScore.AccountId == InAsyncOp.GetParams().AccountId) { FoundUser = true; break; } CurrentNode = CurrentNode->GetNextNode(); ++UserRank; } if (FoundUser) { int32 StartIndex = (int32)UserRank + InAsyncOp.GetParams().Offset; StartIndex = FMath::Max(StartIndex, 0); Private::ReadEntriesInRange(LeaderboardData->UserScoreList, StartIndex, InAsyncOp.GetParams().Limit, Result.Entries); } } InAsyncOp.SetResult(MoveTemp(Result)); }) .Enqueue(GetSerialQueue())
299 Возвращает Op->GetHandle()
```

<a id="sym-548541"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesAroundUser::__anon79497a0f0402

Plugins/Online/OnlineServicesNull/Source/Private/Online/LeaderboardsNull.cpp, строка 266 · function

```
UE::Online::FLeaderboardsNull::ReadEntriesAroundUser::__anon79497a0f0402(TOnlineAsyncOp<FReadEntriesAroundUser>& InAsyncOp)
```

Лямбда AST · строки 266–296

```
265 Захват лямбды — [this]
267 Объявляет — FReadEntriesAroundUser::Result Result;
269 Если (FLeaderboardDataNull* LeaderboardData = LeaderboardsData.FindByPredicate(FFindLeaderboardDataByName(InAsyncOp.GetParams().BoardName)))
271   Объявляет — bool FoundUser = false;
272   Объявляет — uint32 UserRank = 0;
273   Объявляет — TDoubleLinkedList<FUserScoreNull>::TDoubleLinkedListNode* CurrentNode = LeaderboardData->UserScoreList.GetHead();
274   Цикл с условием — while (CurrentNode)
276     Объявляет — const FUserScoreNull& UserScore = CurrentNode->GetValue();
277     Если (UserScore.AccountId == InAsyncOp.GetParams().AccountId)
279       Записывает в FoundUser значение true
280       Выходит из ближайшего цикла или switch — break;
283     Записывает в CurrentNode значение CurrentNode->GetNextNode()
284     Операция — ++UserRank
287   Если (FoundUser)
289     Объявляет — int32 StartIndex = (int32)UserRank + InAsyncOp.GetParams().Offset;
290     Записывает в StartIndex значение FMath::Max(StartIndex, 0)
291     Вызывает Private::ReadEntriesInRange(LeaderboardData->UserScoreList, StartIndex, InAsyncOp.GetParams().Limit, Result.Entries)
295 Вызывает InAsyncOp.SetResult(MoveTemp(Result))
```

<a id="sym-548542"></a>

## UE::Online::FLobbyNull::FLobbyNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 14 · function

```
UE::Online::FLobbyNull::FLobbyNull()
```

AST · строки 14–46

```
15 Инициализирует — : Data(MakeShared<FLobby>())
17 Объявляет — bool bCanBindAll;
18 Записывает в HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bCanBindAll)
24 Объявляет — uint32 HostIp = 0;
25 Вызывает HostAddr->GetIp(HostIp)
27 Если ((HostIp & 0xff000000) == 0x7f000000)
29   Вызывает HostAddr->SetIp(0x7f000001)
33 Объявляет — const int32 NetDriverPort = GetPortFromNetDriver(NAME_None);
34 Если (HostAddr->IsPortValid(NetDriverPort))
36   Вызывает HostAddr->SetPort(NetDriverPort)
39 Если (HostAddr->GetPort() == 0)
41   Вызывает HostAddr->SetPort(7777)
44 Вызывает HostAddr->GetIp(HostAddrIp)
45 Вызывает HostAddr->GetPort(HostAddrPort)
```

<a id="sym-548543"></a>

## UE::Online::FLobbiesNull::FLobbiesNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 48 · function

```
UE::Online::FLobbiesNull::FLobbiesNull(FOnlineServicesNull & InServices)
```

AST · строки 48–53

```
49 Инициализирует — : FLobbiesCommon(InServices) , Services(InServices)
51 Пустое тело функции.
```

<a id="sym-548544"></a>

## UE::Online::FLobbiesNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 55 · function

```
void UE::Online::FLobbiesNull::Initialize()
```

Передаёт управление FLobbiesCommon::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает FLobbiesCommon::Initialize()
```

<a id="sym-548545"></a>

## UE::Online::FLobbiesNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 60 · function

```
void UE::Online::FLobbiesNull::PreShutdown()
```

AST · строки 60–63

```
61 Пустое тело функции.
```

<a id="sym-548546"></a>

## UE::Online::FLobbiesNull::Tick

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 65 · function

```
void UE::Online::FLobbiesNull::Tick(float DeltaSeconds)
```

Передаёт управление LANSessionManager.Tick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает LANSessionManager.Tick(DeltaSeconds)
```

<a id="sym-548547"></a>

## UE::Online::FLobbiesNull::CreateLobby

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 70 · function

```
TOnlineAsyncOpHandle<FCreateLobby> UE::Online::FLobbiesNull::CreateLobby(FCreateLobby::Params && Params)
```

AST · строки 70–110

```
72 Объявляет — TOnlineAsyncOpRef<FCreateLobby> Op = GetOp<FCreateLobby>(MoveTemp(Params));
74 Если (Params.bPresenceEnabled)
76   Объявляет — TOnlineResult<FGetPresenceLobby> GetPresenceLobbyResult = GetPresenceLobby({ Params.LocalAccountId });
77   Если (GetPresenceLobbyResult.IsOk())
79     Вызывает UE_LOGF(LogTemp, Warning, "[%ls] Failed: bPresenceEnabled was set to true, but there is already a presence Lobby", UTF8_TO_TCHAR(__FUNCTION__))
80     Вызывает Op->SetError(Errors::InvalidState())
81     Возвращает Op->GetHandle()
85 Объявляет — TSharedRef<FLobbyNull> Lobby = CreateNamedLobby(Op->GetParams());
87 Объявляет — int Result = UpdateLANStatus();
92 Если (Result != ONLINE_SUCCESS)
95   Вызывает RemoveLobbyFromRef(Lobby)
96   Вызывает Op->SetError(Errors::Unknown())
98 Иначе
100   Если (Params.bPresenceEnabled)
102     Вызывает PresenceLobbiesUserMap.FindOrAdd(Params.LocalAccountId, Lobby->Data->LobbyId)
106   Вызывает Op->SetResult(FCreateLobby::Result{Lobby->Data})
109 Возвращает Op->GetHandle()
```

<a id="sym-548548"></a>

## UE::Online::FLobbiesNull::FindLobbies

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 112 · function

```
TOnlineAsyncOpHandle<FFindLobbies> UE::Online::FLobbiesNull::FindLobbies(FFindLobbies::Params && Params)
```

AST · строки 112–124

```
114 Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::FindLobbies")
115 Если (!CurrentLobbySearch.IsValid())
117   Записывает в CurrentLobbySearch значение MakeShared<FFindLobbies::Result>()
118   Записывает в CurrentLobbySearchHandle значение GetOp<FFindLobbies>(MoveTemp(Params))
120   Вызывает FindLANSession()
123 Возвращает CurrentLobbySearchHandle->GetHandle()
```

<a id="sym-548549"></a>

## UE::Online::FLobbiesNull::JoinLobby

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 126 · function

```
TOnlineAsyncOpHandle<FJoinLobby> UE::Online::FLobbiesNull::JoinLobby(FJoinLobby::Params && Params)
```

AST с фрагментами · строки 126–171

```
128 Объявляет — TOnlineAsyncOpRef<FJoinLobby> Op = GetOp<FJoinLobby>(MoveTemp(Params));
130 Если (Params.bPresenceEnabled)
132   Объявляет — TOnlineResult<FGetPresenceLobby> GetPresenceLobbyResult = GetPresenceLobby({ Params.LocalAccountId });
133   Если (GetPresenceLobbyResult.IsOk())
135     Вызывает UE_LOGF(LogTemp, Warning, "[%ls] Failed: bPresenceEnabled was set to true, but there is already a presence Lobby", UTF8_TO_TCHAR(__FUNCTION__))
136     Вызывает Op->SetError(Errors::InvalidState())
137     Возвращает Op->GetHandle()
141 Объявляет — const FName& LobbyName = Op->GetParams().LocalName;
142 Объявляет — TSharedPtr<FLobbyNull> Lobby = GetLobby(Op->GetParams().LobbyId);
143 Объявляет — TSharedPtr<FLobbyNull> ExistingLobby = GetNamedLobby(LobbyName);
145 Если (!ExistingLobby.IsValid() && Lobby.IsValid())
147   Вызывает AddNamedLobby(Lobby.ToSharedRef(), LobbyName)
149   Если (Params.bPresenceEnabled)
151     Вызывает PresenceLobbiesUserMap.FindOrAdd(Params.LocalAccountId, Lobby->Data->LobbyId)
154 Иначе
156   Если (!Lobby.IsValid())
158     Вызывает UE_LOGF(LogOnlineServices, Warning, "Failed to find a lobby with ID %d", Op->GetParams().LobbyId.GetHandle())
160   Иначе
162     Вызывает UE_LOGF(LogOnlineServices, Warning, "Lobby with name %ls already exists", *LobbyName.ToString())
164   Вызывает Op->SetError(Errors::RequestFailure())
165   Возвращает Op->GetHandle()
168 Вызывает Op->SetResult(FJoinLobby::Result{Lobby->Data})
169 Возвращает Op->GetHandle()
```

<a id="sym-548550"></a>

## UE::Online::FLobbiesNull::LeaveLobby

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 173 · function

```
TOnlineAsyncOpHandle<FLeaveLobby> UE::Online::FLobbiesNull::LeaveLobby(FLeaveLobby::Params && Params)
```

AST · строки 173–190

```
175 Объявляет — TOnlineAsyncOpRef<FLeaveLobby> Op = GetOp<FLeaveLobby>(MoveTemp(Params));
176 Вызывает RemoveLobbyFromId(Op->GetParams().LobbyId)
179 Объявляет — TOnlineResult<FIsPresenceLobby> IsPresenceLobbyResult = IsPresenceLobby({ Params.LocalAccountId, Params.LobbyId });
180 Если (IsPresenceLobbyResult.IsOk())
182   Если (IsPresenceLobbyResult.GetOkValue().bIsPresenceLobby)
184     Вызывает PresenceLobbiesUserMap.Remove(Params.LocalAccountId)
188 Вызывает Op->SetResult(FLeaveLobby::Result{})
189 Возвращает Op->GetHandle()
```

<a id="sym-548551"></a>

## UE::Online::FLobbiesNull::CreateNamedLobby

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 192 · function

```
TSharedRef<FLobbyNull> UE::Online::FLobbiesNull::CreateNamedLobby(const FCreateLobby::Params & Params)
```

AST · строки 192–214

```
195 Объявляет — TSharedRef<FLobbyNull> Lobby = NamedLobbies.Add(Params.LocalName, MakeShared<FLobbyNull>());
196 Записывает в Lobby->Data->LobbyId значение FOnlineLobbyIdRegistryNull::Get().GetNext()
197 Записывает в Lobby->Data->OwnerAccountId значение Params.LocalAccountId
198 Записывает в Lobby->Data->LocalName значение Params.LocalName
200 Записывает в Lobby->Data->JoinPolicy значение ELobbyJoinPolicy::PublicAdvertised
201 Записывает в Lobby->Data->Attributes значение Params.Attributes
202 Записывает в Lobby->Data->MaxMembers значение 100
205 Объявляет — TSharedRef<FLobbyMember> NewMember = MakeShared<FLobbyMember>();
206 Записывает в NewMember->AccountId значение Params.LocalAccountId
207 Записывает в NewMember->Attributes значение Params.UserAttributes
209 Вызывает Lobby->Data->Members.Add(Params.LocalAccountId, NewMember)
211 Вызывает AllLobbies.Add(Lobby->Data->LobbyId, Lobby)
213 Возвращает Lobby
```

<a id="sym-548552"></a>

## UE::Online::FLobbiesNull::FindLANSession

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 216 · function

```
uint32 UE::Online::FLobbiesNull::FindLANSession()
```

AST · строки 216–248

```
218 Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::FindLANSession")
219 Объявляет — uint32 Return = ONLINE_IO_PENDING;
222 Вызывает GenerateNonce((uint8*)&LANSessionManager.LanNonce, 8)
224 Объявляет — FOnValidResponsePacketDelegate ResponseDelegate = FOnValidResponsePacketDelegate::CreateRaw(this, &FLobbiesNull::OnValidResponsePacketReceived);
225 Объявляет — FOnSearchingTimeoutDelegate TimeoutDelegate = FOnSearchingTimeoutDelegate::CreateRaw(this, &FLobbiesNull::OnLANSearchTimeout);
227 Объявляет — FNboSerializeToBuffer Packet(LAN_BEACON_MAX_PACKET_SIZE);
228 Вызывает LANSessionManager.CreateClientQueryPacket(Packet, LANSessionManager.LanNonce)
229 Если (LANSessionManager.Search(Packet, ResponseDelegate, TimeoutDelegate) == false)
231   Вызывает UE_LOGF(LogOnlineServices, Warning, "FLobbiesNull::FindLANSession: Failed, returning")
232   Записывает в Return значение ONLINE_FAIL
234   Вызывает FinalizeLANSearch()
237   Вызывает CurrentLobbySearchHandle->SetError(Errors::Unknown())
238   Записывает в CurrentLobbySearch значение nullptr
239   Записывает в CurrentLobbySearchHandle значение nullptr
241 Иначе
243   Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::FindLANSession: searching....")
247 Возвращает Return
```

<a id="sym-548553"></a>

## UE::Online::FLobbiesNull::NeedsToAdvertise

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 250 · function

```
bool UE::Online::FLobbiesNull::NeedsToAdvertise()
```

AST · строки 250–254

```
253 Возвращает !NamedLobbies.IsEmpty()
```

<a id="sym-548554"></a>

## UE::Online::FLobbiesNull::UpdateLANStatus

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 256 · function

```
uint32 UE::Online::FLobbiesNull::UpdateLANStatus()
```

AST · строки 256–287

```
258 Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::UpdateLANStatus")
259 Объявляет — uint32 Result = ONLINE_SUCCESS;
261 Если ( NeedsToAdvertise() )
264   Если (LANSessionManager.GetBeaconState() == ELanBeaconState::NotUsingLanBeacon)
266     Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::UpdateLANStatus- Hosting..")
267     Объявляет — FOnValidQueryPacketDelegate QueryPacketDelegate = FOnValidQueryPacketDelegate::CreateRaw(this, &FLobbiesNull::OnValidQueryPacketReceived);
268     Если (!LANSessionManager.Host(QueryPacketDelegate))
270       Вызывает UE_LOGF(LogOnlineServices, Warning, "FLobbiesNull::Failed to host!")
271       Записывает в Result значение ONLINE_FAIL
273       Вызывает LANSessionManager.StopLANSession()
277 Иначе
279   Если (LANSessionManager.GetBeaconState() != ELanBeaconState::Searching)
282     Вызывает LANSessionManager.StopLANSession()
286 Возвращает Result
```

<a id="sym-548555"></a>

## UE::Online::FLobbiesNull::AppendLobbyToPacket

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 289 · function

```
void UE::Online::FLobbiesNull::AppendLobbyToPacket(FNboSerializeToBuffer & Packet,const TSharedRef<FLobbyNull> & Lobby)
```

AST · строки 289–305

```
291 Объявляет — using namespace NboSerializerNullSvc;
294 Вызывает UE_LOGF(LogOnlineServices, Verbose, "AppendLobbyToPacket: Appending IP %ls", *Lobby->HostAddr->ToString(true))
296 Вызывает SerializeToBuffer(Packet, Lobby->Data->OwnerAccountId)
297 Вызывает SerializeToBuffer(Packet, Lobby->Data->Attributes)
298 Операция — Packet << TEXT("Temp:Owner") // todo: owner name << Lobby->HostAddrIp << Lobby->HostAddrPort << 100 // todo: num private connections << 100
```

<a id="sym-548556"></a>

## UE::Online::FLobbiesNull::OnValidQueryPacketReceived

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 307 · function

```
void UE::Online::FLobbiesNull::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

AST · строки 307–334

```
309 Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::OnValidQueryPacketReceived")
311 Перебор — for (TPair<FName, TSharedRef<FLobbyNull>>& Pair : NamedLobbies)
313   Объявляет — const TSharedRef<FLobbyNull>& Lobby = Pair.Value;
317   Объявляет — FNboSerializeToBuffer Packet(LAN_BEACON_MAX_PACKET_SIZE);
319   Вызывает LANSessionManager.CreateHostResponsePacket(Packet, ClientNonce)
322   Вызывает AppendLobbyToPacket(Packet, Lobby)
325   Если (!Packet.HasOverflow())
327     Вызывает LANSessionManager.BroadcastPacket(Packet, Packet.GetByteCount())
329   Иначе
331     Вызывает UE_LOGF(LogOnlineServices, Warning, "LAN broadcast packet overflow, cannot broadcast on LAN")
```

<a id="sym-548557"></a>

## UE::Online::FLobbiesNull::ReadLobbyFromPacket

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 336 · function

```
void UE::Online::FLobbiesNull::ReadLobbyFromPacket(FNboSerializeFromBuffer & Packet,const TSharedRef<FLobbyNull> & Session)
```

AST · строки 336–369

```
338 Объявляет — using namespace NboSerializerNullSvc;
340 Вызывает UE_LOGF(LogOnlineServices, Verbose, "Reading session information from server")
343 Объявляет — FAccountId OwningAccountId;
344 Объявляет — FString OwningUserName;
345 Объявляет — uint32 NumOpenPrivateConnections, NumOpenPublicConnections;
346 Вызывает SerializeFromBuffer(Packet, OwningAccountId)
347 Вызывает SerializeFromBuffer(Packet, Session->Data->Attributes)
348 Операция — Packet >> OwningUserName >> Session->HostAddrIp >> Session->HostAddrPort >> NumOpenPrivateConnections >> NumOpenPublicConnections
354 Записывает в Session->Data->OwnerAccountId значение OwningAccountId
355 Записывает в Session->HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr()
356 Вызывает Session->HostAddr->SetIp(Session->HostAddrIp)
357 Вызывает Session->HostAddr->SetPort(Session->HostAddrPort)
358 Вызывает Session->Data->Attributes.Add(FName(TEXT("ConnectAddress")), Session->HostAddr->ToString(true))
359 Записывает в Session->Data->LobbyId значение FOnlineLobbyIdRegistryNull::Get().GetNext()
360 Вызывает UE_LOGF(LogOnlineServices, Verbose, "ReadLobby: Got IP %ls", *Session->HostAddr->ToString(true))
363 Объявляет — TSharedRef<FLobbyMember> NewMember = MakeShared<FLobbyMember>();
364 Записывает в NewMember->AccountId значение OwningAccountId
365 Вызывает Session->Data->Members.Add(OwningAccountId, NewMember)
366 Вызывает AllLobbies.Add(Session->Data->LobbyId, Session)
```

<a id="sym-548558"></a>

## UE::Online::FLobbiesNull::OnValidResponsePacketReceived

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 371 · function

```
void UE::Online::FLobbiesNull::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

AST · строки 371–395

```
373 Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::OnValidResponsePacketReceived")
374 Если (CurrentLobbySearch.IsValid())
376   Объявляет — TSharedRef<FLobbyNull> Lobby = MakeShared<FLobbyNull>();
383   Объявляет — FNboSerializeFromBuffer Packet(PacketData, PacketLength);
385   Вызывает ReadLobbyFromPacket(Packet, Lobby)
387   Вызывает CurrentLobbySearch->Lobbies.Add(Lobby->Data)
391 Иначе
393   Вызывает UE_LOGF(LogOnlineServices, Warning, "Failed to create new online game settings object")
```

<a id="sym-548559"></a>

## UE::Online::FLobbiesNull::FinalizeLANSearch

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 397 · function

```
uint32 UE::Online::FLobbiesNull::FinalizeLANSearch()
```

AST · строки 397–406

```
399 Вызывает UE_LOGF(LogOnlineServices, Verbose, "FLobbiesNull::FinalizeLANSearch")
400 Если (LANSessionManager.GetBeaconState() == ELanBeaconState::Searching)
402   Вызывает LANSessionManager.StopLANSession()
405 Возвращает UpdateLANStatus()
```

<a id="sym-548560"></a>

## UE::Online::FLobbiesNull::OnLANSearchTimeout

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 408 · function

```
void UE::Online::FLobbiesNull::OnLANSearchTimeout()
```

AST · строки 408–435

```
410 Вызывает UE_LOGF(LogOnlineServices, Warning, "FLobbiesNull::OnLANSearchTimeout")
411 Вызывает FinalizeLANSearch()
413 Если (CurrentLobbySearch.IsValid())
415   Если (CurrentLobbySearch->Lobbies.Num() > 0)
417     Вызывает UE_LOGF(LogOnlineServices, Warning, "FLobbiesNull::OnLANSearchTimeout: Had results!")
420     Объявляет — FFindLobbies::Result Result = *CurrentLobbySearch;
421     Вызывает CurrentLobbySearchHandle->SetResult(MoveTemp(Result))
423     Вызывает CurrentLobbySearch.Reset()
424     Вызывает CurrentLobbySearchHandle.Reset()
425     Завершает вызов без значения
429 Вызывает UE_LOGF(LogOnlineServices, Warning, "FLobbiesNull::OnLANSearchTimeout: no results")
431 Вызывает CurrentLobbySearchHandle->SetError(Errors::Unknown())
432 Вызывает CurrentLobbySearch.Reset()
433 Вызывает CurrentLobbySearchHandle.Reset()
```

<a id="sym-548561"></a>

## UE::Online::FLobbiesNull::GetJoinedLobbies

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbiesNull.cpp, строка 437 · function

```
TOnlineResult<FGetJoinedLobbies> UE::Online::FLobbiesNull::GetJoinedLobbies(FGetJoinedLobbies::Params && Params)
```

AST · строки 437–445

```
439 Объявляет — FGetJoinedLobbies::Result Result;
440 Перебор — for (TPair<FName, TSharedRef<FLobbyNull>>& Pair : NamedLobbies)
442   Вызывает Result.Lobbies.Add(Pair.Value->Data)
444 Возвращает TOnlineResult<FGetJoinedLobbies>(MoveTemp(Result))
```

<a id="sym-548562"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::Get

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 7 · function

```
FOnlineLobbyIdRegistryNull & UE::Online::FOnlineLobbyIdRegistryNull::Get()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FOnlineLobbyIdRegistryNull Instance;
10 Возвращает Instance
```

<a id="sym-548563"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::Find

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 13 · function

```
const FLobbyId * UE::Online::FOnlineLobbyIdRegistryNull::Find(FString LobbyIdStr)
```

Возвращает результат StringToId.Find с аргументами LobbyIdStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает StringToId.Find(LobbyIdStr)
```

<a id="sym-548564"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::FindOrAdd

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 18 · function

```
FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::FindOrAdd(FString LobbyIdStr)
```

AST · строки 18–31

```
20 Объявляет — const FLobbyId* Entry = StringToId.Find(LobbyIdStr);
21 Если (Entry)
23   Возвращает *Entry
26 Вызывает Ids.Add(LobbyIdStr)
27 Объявляет — FLobbyId LobbyId(EOnlineServices::Null, Ids.Num());
28 Вызывает StringToId.Add(LobbyIdStr, LobbyId)
30 Возвращает LobbyId
```

<a id="sym-548565"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::GetNext

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 33 · function

```
UE::Online::FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::GetNext()
```

AST · строки 33–36

```
35 Возвращает FindOrAdd(FGuid::NewGuid().ToString())
```

<a id="sym-548566"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::GetInternal

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 39 · function

```
const FString * UE::Online::FOnlineLobbyIdRegistryNull::GetInternal(const FLobbyId & LobbyId) const
```

AST · строки 39–46

```
41 Если (LobbyId.GetOnlineServicesType() == EOnlineServices::Null && LobbyId.GetHandle() <= (uint32)Ids.Num())
43   Возвращает &Ids[LobbyId.GetHandle()-1]
45 Возвращает nullptr
```

<a id="sym-548567"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::ToString

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 48 · function

```
FString UE::Online::FOnlineLobbyIdRegistryNull::ToString(const FLobbyId & LobbyId) const
```

AST · строки 48–56

```
50 Если (const FString* Id = GetInternal(LobbyId))
52   Возвращает *Id
55 Возвращает FString(TEXT("Invalid"))
```

<a id="sym-548568"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::ToLogString

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 58 · function

```
FString UE::Online::FOnlineLobbyIdRegistryNull::ToLogString(const FLobbyId & LobbyId) const
```

Возвращает результат ToString с аргументами LobbyId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает ToString(LobbyId)
```

<a id="sym-548569"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::ToReplicationData

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 63 · function

```
TArray<uint8> UE::Online::FOnlineLobbyIdRegistryNull::ToReplicationData(const FLobbyId & LobbyId) const
```

AST · строки 63–74

```
65 Если (const FString* Id = GetInternal(LobbyId))
67   Объявляет — TArray<uint8> ReplicationData;
68   Вызывает ReplicationData.Reserve(Id->Len())
69   Вызывает StringToBytes(*Id, ReplicationData.GetData(), Id->Len())
70   Возвращает ReplicationData
73 Возвращает TArray<uint8>()
73 Операция — ;
```

<a id="sym-548570"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::FromReplicationData

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 76 · function

```
FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::FromReplicationData(const TArray<uint8> & ReplicationData)
```

AST · строки 76–79

```
78 Возвращает FromStringData(BytesToString(ReplicationData.GetData(), ReplicationData.Num()))
```

<a id="sym-548571"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::FromStringData

Plugins/Online/OnlineServicesNull/Source/Private/Online/LobbyRegistryNull.cpp, строка 81 · function

```
FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::FromStringData(const FString & StringData)
```

AST · строки 81–88

```
83 Если (StringData.Len() > 0)
85   Возвращает FindOrAdd(StringData)
87 Возвращает FLobbyId()
```

<a id="sym-548572"></a>

## UE::Online::FOnlineServicesNull::FOnlineServicesNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNull.cpp, строка 32 · function

```
UE::Online::FOnlineServicesNull::FOnlineServicesNull(FName InInstanceName,FName InInstanceConfigName)
```

AST · строки 32–35

```
33 Инициализирует — : FOnlineServicesCommon(TEXT("Null"), InInstanceName, InInstanceConfigName)
34 Пустое тело функции.
```

<a id="sym-548573"></a>

## UE::Online::FOnlineServicesNull::RegisterComponents

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNull.cpp, строка 37 · function

```
void UE::Online::FOnlineServicesNull::RegisterComponents()
```

AST · строки 37–49

```
39 Вызывает Components.Register<FAchievementsNull>(*this)
40 Вызывает Components.Register<FAuthNull>(*this)
41 Вызывает Components.Register<FPresenceNull>(*this)
42 Вызывает Components.Register<FLeaderboardsNull>(*this)
43 Вызывает Components.Register<FLobbiesNull>(*this)
44 Вызывает Components.Register<FStatsNull>(*this)
45 Вызывает Components.Register<FTitleFileNull>(*this)
46 Вызывает Components.Register<FUserFileNull>(*this)
47 Вызывает Components.Register<FSessionsNull>(*this)
48 Вызывает FOnlineServicesCommon::RegisterComponents()
```

<a id="sym-548574"></a>

## UE::Online::FOnlineServicesNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNull.cpp, строка 51 · function

```
void UE::Online::FOnlineServicesNull::PreShutdown()
```

AST · строки 51–64

```
53 Вызывает FOnlineServicesCommon::PreShutdown()
55 Вызывает Components.Unregister<FAchievementsNull>()
56 Вызывает Components.Unregister<FAuthNull>()
57 Вызывает Components.Unregister<FPresenceNull>()
58 Вызывает Components.Unregister<FLeaderboardsNull>()
59 Вызывает Components.Unregister<FLobbiesNull>()
60 Вызывает Components.Unregister<FStatsNull>()
61 Вызывает Components.Unregister<FTitleFileNull>()
62 Вызывает Components.Unregister<FUserFileNull>()
63 Вызывает Components.Unregister<FSessionsNull>()
```

<a id="sym-548575"></a>

## UE::Online::FOnlineServicesNull::GetResolvedConnectString

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNull.cpp, строка 66 · function

```
TOnlineResult<FGetResolvedConnectString> UE::Online::FOnlineServicesNull::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

AST · строки 66–139

```
68 Если (Params.LobbyId.IsValid())
70   Объявляет — ILobbiesPtr LobbiesPtr = GetLobbiesInterface();
71   Вызывает check(LobbiesPtr)
73   Объявляет — TOnlineResult<FGetJoinedLobbies> JoinedLobbies = LobbiesPtr->GetJoinedLobbies({ Params.LocalAccountId });
74   Если (JoinedLobbies.IsOk())
76     Перебор — for (TSharedRef<const FLobby>& Lobby : JoinedLobbies.GetOkValue().Lobbies)
78       Если (Lobby->LobbyId == Params.LobbyId)
80         Объявляет — FName Tag = FName(TEXT("ConnectAddress"));
81         Если (Lobby->Attributes.Contains(Tag))
83           Объявляет — FGetResolvedConnectString::Result Result;
84           Записывает в Result.ResolvedConnectString значение Lobby->Attributes[Tag].GetString()
85           Возвращает TOnlineResult<FGetResolvedConnectString>(Result)
87         Иначе
89           Переходит к следующей итерации — continue;
95     Возвращает TOnlineResult<FGetResolvedConnectString>(Errors::InvalidParams())
97   Иначе
99     Возвращает TOnlineResult<FGetResolvedConnectString>(JoinedLobbies.GetErrorValue())
102 Иначе
102   Если (Params.SessionId.IsValid())
104     Объявляет — ISessionsPtr SessionsPtr = GetSessionsInterface();
105     Вызывает check(SessionsPtr)
107     Объявляет — TOnlineResult<FGetAllSessions> JoinedSessions = SessionsPtr->GetAllSessions({ Params.LocalAccountId });
108     Если (JoinedSessions.IsOk())
110       Перебор — for (TSharedRef<const ISession>& Session : JoinedSessions.GetOkValue().Sessions)
112         Если (Session->GetSessionId() == Params.SessionId)
114           Если (Session->GetSessionSettings().CustomSettings.Contains(CONNECT_STRING_TAG))
116             Объявляет — FGetResolvedConnectString::Result Result;
117             Записывает в Result.ResolvedConnectString значение Session->GetSessionSettings().CustomSettings[CONNECT_STRING_TAG].Data.GetString()
118             Возвращает TOnlineResult<FGetResolvedConnectString>(Result)
120           Иначе
122             Переходит к следующей итерации — continue;
128       Возвращает TOnlineResult<FGetResolvedConnectString>(Errors::InvalidParams())
130     Иначе
132       Возвращает TOnlineResult<FGetResolvedConnectString>(JoinedSessions.GetErrorValue())
135   Иначе
137     Возвращает TOnlineResult<FGetResolvedConnectString>(Errors::InvalidParams())
```

<a id="sym-548576"></a>

## UE::Online::FOnlineServicesNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNull.cpp, строка 141 · function

```
void UE::Online::FOnlineServicesNull::Initialize()
```

AST · строки 141–150

```
143 Объявляет — FNullPlatformConfig NullPlatformConfig;
144 Вызывает LoadConfig(NullPlatformConfig)
149 Вызывает FOnlineServicesCommon::Initialize()
```

<a id="sym-548577"></a>

## UE::Online::FOnlineServicesFactoryNull::~FOnlineServicesFactoryNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNullModule.cpp, строка 17 · function

```
UE::Online::FOnlineServicesFactoryNull::~FOnlineServicesFactoryNull()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-548578"></a>

## UE::Online::FOnlineServicesFactoryNull::Create

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNullModule.cpp, строка 18 · function

```
TSharedPtr<IOnlineServices> UE::Online::FOnlineServicesFactoryNull::Create(FName InInstanceName,FName InstanceConfigName)
```

AST · строки 18–21

```
20 Возвращает MakeShared<FOnlineServicesNull>(InInstanceName, InstanceConfigName)
```

<a id="sym-548579"></a>

## UE::Online::FOnlineServicesNullModule::GetRegistryPriority

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNullModule.cpp, строка 25 · function

```
int UE::Online::FOnlineServicesNullModule::GetRegistryPriority()
```

AST · строки 25–28

```
27 Возвращает 0
```

<a id="sym-548580"></a>

## UE::Online::FOnlineServicesNullModule::StartupModule

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNullModule.cpp, строка 30 · function

```
void UE::Online::FOnlineServicesNullModule::StartupModule()
```

AST · строки 30–42

```
33 Объявляет — const FName OnlineServicesInterfaceModuleName = TEXT("OnlineServicesInterface");
34 Если (!FModuleManager::Get().IsModuleLoaded(OnlineServicesInterfaceModuleName))
36   Вызывает FModuleManager::Get().LoadModuleChecked(OnlineServicesInterfaceModuleName)
39 Вызывает FOnlineServicesRegistry::Get().RegisterServicesFactory(EOnlineServices::Null, MakeUnique<FOnlineServicesFactoryNull>())
40 Вызывает FOnlineIdRegistryRegistry::Get().RegisterAccountIdRegistry(EOnlineServices::Null, &FOnlineAccountIdRegistryNull::Get())
41 Вызывает FOnlineIdRegistryRegistry::Get().RegisterSessionIdRegistry(EOnlineServices::Null, &FOnlineSessionIdRegistryNull::Get())
```

<a id="sym-548581"></a>

## UE::Online::FOnlineServicesNullModule::ShutdownModule

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNullModule.cpp, строка 44 · function

```
void UE::Online::FOnlineServicesNullModule::ShutdownModule()
```

AST · строки 44–49

```
46 Вызывает FOnlineServicesRegistry::Get().UnregisterServicesFactory(EOnlineServices::Null)
47 Вызывает FOnlineIdRegistryRegistry::Get().UnregisterAccountIdRegistry(EOnlineServices::Null)
48 Вызывает FOnlineIdRegistryRegistry::Get().UnregisterSessionIdRegistry(EOnlineServices::Null)
```

<a id="sym-548582"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineServicesNull/Source/Private/Online/OnlineServicesNullModule.cpp, строка 53 · prototype

```
IMPLEMENT_MODULE(UE::Online::FOnlineServicesNullModule,OnlineServicesNull)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-548583"></a>

## UE::Online::FPresenceNull::FPresenceNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 8 · function

```
UE::Online::FPresenceNull::FPresenceNull(FOnlineServicesNull & InServices)
```

AST · строки 8–12

```
9 Инициализирует — : FPresenceCommon(InServices)
10 Пустое тело функции.
```

<a id="sym-548584"></a>

## UE::Online::FPresenceNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 14 · function

```
void UE::Online::FPresenceNull::Initialize()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-548585"></a>

## UE::Online::FPresenceNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 19 · function

```
void UE::Online::FPresenceNull::PreShutdown()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-548586"></a>

## UE::Online::FPresenceNull::QueryPresence

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 24 · function

```
TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceNull::QueryPresence(FQueryPresence::Params && Params)
```

AST · строки 24–50

```
27 Объявляет — TOnlineAsyncOpRef<FQueryPresence> Op = GetOp<FQueryPresence>(MoveTemp(Params));
29 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryPresence>& InAsyncOp) mutable { const FQueryPresence::Params& Params = InAsyncOp.GetParams(); if(Params.bListenToChanges) { PresenceListeners.FindOrAdd(Params.LocalAccountId).Add(Params.TargetAccountId); } if(Presences.Contains(Params.TargetAccountId)) { InAsyncOp.SetResult({Presences.FindChecked(Params.TargetAccountId)}); } else { InAsyncOp.SetError(Errors::NotFound()); } }) .Enqueue(GetSerialQueue())
49 Возвращает Op->GetHandle()
```

<a id="sym-548587"></a>

## UE::Online::FPresenceNull::QueryPresence::__anon043c89fc0102

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 30 · function

```
UE::Online::FPresenceNull::QueryPresence::__anon043c89fc0102(TOnlineAsyncOp<FQueryPresence>& InAsyncOp)
```

Лямбда AST · строки 30–46

```
29 Захват лямбды — [this]
31 Объявляет — const FQueryPresence::Params& Params = InAsyncOp.GetParams();
33 Если (Params.bListenToChanges)
35   Вызывает PresenceListeners.FindOrAdd(Params.LocalAccountId).Add(Params.TargetAccountId)
38 Если (Presences.Contains(Params.TargetAccountId))
40   Вызывает InAsyncOp.SetResult({Presences.FindChecked(Params.TargetAccountId)})
42 Иначе
44   Вызывает InAsyncOp.SetError(Errors::NotFound())
```

<a id="sym-548588"></a>

## UE::Online::FPresenceNull::GetCachedPresence

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 52 · function

```
TOnlineResult<FGetCachedPresence> UE::Online::FPresenceNull::GetCachedPresence(FGetCachedPresence::Params && Params)
```

AST · строки 52–62

```
54 Если (Presences.Contains(Params.LocalAccountId))
56   Возвращает TOnlineResult<FGetCachedPresence>({Presences.FindChecked(Params.LocalAccountId)})
58 Иначе
60   Возвращает TOnlineResult<FGetCachedPresence>(Errors::NotFound())
```

<a id="sym-548589"></a>

## UE::Online::FPresenceNull::UpdatePresence

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 64 · function

```
TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceNull::UpdatePresence(FUpdatePresence::Params && Params)
```

AST · строки 64–87

```
67 Объявляет — TOnlineAsyncOpRef<FUpdatePresence> Op = GetOp<FUpdatePresence>(MoveTemp(Params));
69 Вызывает Op->Then([this](TOnlineAsyncOp<FUpdatePresence>& InAsyncOp) mutable { const FUpdatePresence::Params& Params = InAsyncOp.GetParams(); Presences.Add(Params.LocalAccountId, Params.Presence); for (const TPair<FAccountId, TSet<FAccountId>>& Pairs : PresenceListeners) { if (Pairs.Value.Contains(Params.LocalAccountId)) { OnPresenceUpdatedEvent.Broadcast({Pairs.Key, Params.Presence}); } } InAsyncOp.SetResult({}); }) .Enqueue(GetSerialQueue())
86 Возвращает Op->GetHandle()
```

<a id="sym-548590"></a>

## UE::Online::FPresenceNull::UpdatePresence::__anon043c89fc0202

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 70 · function

```
UE::Online::FPresenceNull::UpdatePresence::__anon043c89fc0202(TOnlineAsyncOp<FUpdatePresence>& InAsyncOp)
```

Лямбда AST · строки 70–83

```
69 Захват лямбды — [this]
71 Объявляет — const FUpdatePresence::Params& Params = InAsyncOp.GetParams();
72 Вызывает Presences.Add(Params.LocalAccountId, Params.Presence)
74 Перебор — for (const TPair<FAccountId, TSet<FAccountId>>& Pairs : PresenceListeners)
76   Если (Pairs.Value.Contains(Params.LocalAccountId))
78     Вызывает OnPresenceUpdatedEvent.Broadcast({Pairs.Key, Params.Presence})
82 Вызывает InAsyncOp.SetResult({})
```

<a id="sym-548591"></a>

## UE::Online::FPresenceNull::PartialUpdatePresence

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 89 · function

```
TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceNull::PartialUpdatePresence(FPartialUpdatePresence::Params && Params)
```

AST · строки 89–124

```
92 Объявляет — TOnlineAsyncOpRef<FPartialUpdatePresence> Op = GetOp<FPartialUpdatePresence>(MoveTemp(Params));
94 Вызывает Op->Then([this](TOnlineAsyncOp<FPartialUpdatePresence>& InAsyncOp) mutable { TSharedRef<FUserPresence> NewPresence = MakeShared<FUserPresence>(); const FPartialUpdatePresence::Params::FMutations& Mutations = InAsyncOp.GetParams().Mutations; if (const TSharedRef<const FUserPresence>* const ExistingPresence = Presences.Find(InAsyncOp.GetParams().LocalAccountId)) { *NewPresence = **ExistingPresence; } else { NewPresence->AccountId = InAsyncOp.GetParams().LocalAccountId; } TSharedRef<FUserPresence> MutatedPresence = ApplyPresenceMutations(*NewPresence, Mutations); Presences.Add(InAsyncOp.GetParams().LocalAccountId, MutatedPresence); for (const TPair<FAccountId, TSet<FAccountId>>& Pairs : PresenceListeners) { if (Pairs.Value.Contains(InAsyncOp.GetParams().LocalAccountId)) { OnPresenceUpdatedEvent.Broadcast({ Pairs.Key, MutatedPresence }); } } InAsyncOp.SetResult({}); }) .Enqueue(GetSerialQueue())
123 Возвращает Op->GetHandle()
```

<a id="sym-548592"></a>

## UE::Online::FPresenceNull::PartialUpdatePresence::__anon043c89fc0302

Plugins/Online/OnlineServicesNull/Source/Private/Online/PresenceNull.cpp, строка 95 · function

```
UE::Online::FPresenceNull::PartialUpdatePresence::__anon043c89fc0302(TOnlineAsyncOp<FPartialUpdatePresence>& InAsyncOp)
```

Лямбда AST · строки 95–120

```
94 Захват лямбды — [this]
96 Объявляет — TSharedRef<FUserPresence> NewPresence = MakeShared<FUserPresence>();
97 Объявляет — const FPartialUpdatePresence::Params::FMutations& Mutations = InAsyncOp.GetParams().Mutations;
99 Если (const TSharedRef<const FUserPresence>* const ExistingPresence = Presences.Find(InAsyncOp.GetParams().LocalAccountId))
101   Записывает в *NewPresence значение **ExistingPresence
103 Иначе
105   Записывает в NewPresence->AccountId значение InAsyncOp.GetParams().LocalAccountId
108 Объявляет — TSharedRef<FUserPresence> MutatedPresence = ApplyPresenceMutations(*NewPresence, Mutations);
109 Вызывает Presences.Add(InAsyncOp.GetParams().LocalAccountId, MutatedPresence)
111 Перебор — for (const TPair<FAccountId, TSet<FAccountId>>& Pairs : PresenceListeners)
113   Если (Pairs.Value.Contains(InAsyncOp.GetParams().LocalAccountId))
115     Вызывает OnPresenceUpdatedEvent.Broadcast({ Pairs.Key, MutatedPresence })
119 Вызывает InAsyncOp.SetResult({})
```

<a id="sym-548593"></a>

## UE::Online::FOnlineSessionIdRegistryNull::FOnlineSessionIdRegistryNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/SessionsNull.cpp, строка 12 · function

```
UE::Online::FOnlineSessionIdRegistryNull::FOnlineSessionIdRegistryNull()
```

AST · строки 12–15

```
13 Инициализирует — : FOnlineSessionIdRegistryLAN(EOnlineServices::Null)
14 Пустое тело функции.
```

<a id="sym-548594"></a>

## UE::Online::FOnlineSessionIdRegistryNull::Get

Plugins/Online/OnlineServicesNull/Source/Private/Online/SessionsNull.cpp, строка 17 · function

```
FOnlineSessionIdRegistryNull & UE::Online::FOnlineSessionIdRegistryNull::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FOnlineSessionIdRegistryNull Instance;
20 Возвращает Instance
```

<a id="sym-548595"></a>

## UE::Online::FSessionsNull::FSessionsNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/SessionsNull.cpp, строка 25 · function

```
UE::Online::FSessionsNull::FSessionsNull(FOnlineServicesNull & InServices)
```

AST · строки 25–29

```
26 Инициализирует — : Super(InServices)
27 Пустое тело функции.
```

<a id="sym-548596"></a>

## UE::Online::FSessionsNull::AppendSessionToPacket

Plugins/Online/OnlineServicesNull/Source/Private/Online/SessionsNull.cpp, строка 33 · function

```
void UE::Online::FSessionsNull::AppendSessionToPacket(FNboSerializeToBuffer & Packet,const FSessionLAN & Session)
```

AST · строки 33–42

```
35 Объявляет — using namespace NboSerializerLANSvc;
36 Объявляет — using namespace NboSerializerNullSvc;
38 Вызывает SerializeToBuffer(Packet, Session)
39 Вызывает SerializeToBuffer(Packet, Session.OwnerAccountId)
40 Вызывает SerializeToBuffer(Packet, Session.SessionInfo.SessionId)
41 Вызывает SerializeToBuffer(Packet, Session.SessionMembers)
```

<a id="sym-548597"></a>

## UE::Online::FSessionsNull::ReadSessionFromPacket

Plugins/Online/OnlineServicesNull/Source/Private/Online/SessionsNull.cpp, строка 44 · function

```
void UE::Online::FSessionsNull::ReadSessionFromPacket(FNboSerializeFromBuffer & Packet,FSessionLAN & Session)
```

AST · строки 44–53

```
46 Объявляет — using namespace NboSerializerLANSvc;
47 Объявляет — using namespace NboSerializerNullSvc;
49 Вызывает SerializeFromBuffer(Packet, Session)
50 Вызывает SerializeFromBuffer(Packet, Session.OwnerAccountId)
51 Вызывает SerializeFromBuffer(Packet, Session.SessionInfo.SessionId)
52 Вызывает SerializeFromBuffer(Packet, Session.SessionMembers)
```

<a id="sym-548598"></a>

## UE::Online::FStatsNull::FStatsNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/StatsNull.cpp, строка 8 · function

```
UE::Online::FStatsNull::FStatsNull(FOnlineServicesNull & InOwningSubsystem)
```

AST · строки 8–11

```
9 Инициализирует — : Super(InOwningSubsystem)
10 Пустое тело функции.
```

<a id="sym-548599"></a>

## UE::Online::FTitleFileNull::FTitleFileNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/TitleFileNull.cpp, строка 34 · function

```
UE::Online::FTitleFileNull::FTitleFileNull(FOnlineServicesNull & InOwningSubsystem)
```

AST · строки 34–37

```
35 Инициализирует — : Super(InOwningSubsystem)
36 Пустое тело функции.
```

<a id="sym-548600"></a>

## UE::Online::FTitleFileNull::UpdateConfig

Plugins/Online/OnlineServicesNull/Source/Private/Online/TitleFileNull.cpp, строка 39 · function

```
void UE::Online::FTitleFileNull::UpdateConfig()
```

AST · строки 39–53

```
41 Вызывает Super::UpdateConfig()
43 Объявляет — FTitleFileNullConfig Config;
44 Вызывает TOnlineComponent::LoadConfig(Config)
46 Вызывает TitleFiles.Reset()
48 Перебор — for (FTitleFileNullFileDefinition& File : Config.Files)
50   Объявляет — const FTCHARToUTF8 FileContentsUtf8(*File.Contents);
51   Вызывает TitleFiles.Emplace(MoveTemp(File.Name), MakeShared<FTitleFileContents>((uint8*)FileContentsUtf8.Get(), FileContentsUtf8.Length()))
```

<a id="sym-548601"></a>

## UE::Online::FTitleFileNull::EnumerateFiles

Plugins/Online/OnlineServicesNull/Source/Private/Online/TitleFileNull.cpp, строка 55 · function

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileNull::EnumerateFiles(FTitleFileEnumerateFiles::Params && Params)
```

AST · строки 55–69

```
57 Объявляет — TOnlineAsyncOpRef<FTitleFileEnumerateFiles> Op = GetOp<FTitleFileEnumerateFiles>(MoveTemp(Params));
59 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
61   Вызывает Op->SetError(Errors::InvalidUser())
62   Возвращает Op->GetHandle()
65 Записывает в bEnumerated значение true
67 Вызывает Op->SetResult({})
68 Возвращает Op->GetHandle()
```

<a id="sym-548602"></a>

## UE::Online::FTitleFileNull::GetEnumeratedFiles

Plugins/Online/OnlineServicesNull/Source/Private/Online/TitleFileNull.cpp, строка 71 · function

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileNull::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

AST · строки 71–88

```
73 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
75   Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(Errors::InvalidUser())
78 Если (!bEnumerated)
81   Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(Errors::InvalidState())
84 Объявляет — FTitleFileGetEnumeratedFiles::Result Result;
85 Вызывает TitleFiles.GenerateKeyArray(Result.Filenames)
86 Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(MoveTemp(Result))
```

<a id="sym-548603"></a>

## UE::Online::FTitleFileNull::ReadFile

Plugins/Online/OnlineServicesNull/Source/Private/Online/TitleFileNull.cpp, строка 90 · function

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileNull::ReadFile(FTitleFileReadFile::Params && Params)
```

AST · строки 90–115

```
92 Объявляет — TOnlineAsyncOpRef<FTitleFileReadFile> Op = GetOp<FTitleFileReadFile>(MoveTemp(Params));
94 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Op->GetParams().LocalAccountId))
96   Вызывает Op->SetError(Errors::InvalidUser())
97   Возвращает Op->GetHandle()
100 Если (Op->GetParams().Filename.IsEmpty())
102   Вызывает Op->SetError(Errors::InvalidParams())
103   Возвращает Op->GetHandle()
106 Объявляет — const FTitleFileContentsRef* Found = TitleFiles.Find(Op->GetParams().Filename);
107 Если (!Found)
109   Вызывает Op->SetError(Errors::NotFound())
110   Возвращает Op->GetHandle()
113 Вызывает Op->SetResult({*Found})
114 Возвращает Op->GetHandle()
```

<a id="sym-548604"></a>

## UE::Online::FUserFileNull::FUserFileNull

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 11 · function

```
UE::Online::FUserFileNull::FUserFileNull(FOnlineServicesNull & InOwningSubsystem)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwningSubsystem)
13 Пустое тело функции.
```

<a id="sym-548605"></a>

## UE::Online::FUserFileNull::UpdateConfig

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 16 · function

```
void UE::Online::FUserFileNull::UpdateConfig()
```

AST · строки 16–42

```
18 Объявляет — const TCHAR* ConfigSection = TEXT("OnlineServices.Null.UserFile");
20 Вызывает InitialFileStateFromConfig.Reset()
22 Цикл — for (int FileIdx = 0;; FileIdx++)
24   Объявляет — FString Filename;
25   Вызывает GConfig->GetString(ConfigSection, *FString::Printf(TEXT("File_%d_Name"), FileIdx), Filename, GEngineIni)
26   Если (Filename.IsEmpty())
28     Выходит из ближайшего цикла или switch — break;
31   Объявляет — FString FileContentsStr;
32   Вызывает GConfig->GetString(ConfigSection, *FString::Printf(TEXT("File_%d_Contents"), FileIdx), FileContentsStr, GEngineIni)
34   Если (!FileContentsStr.IsEmpty())
36     Объявляет — const int ArrayLen = FileContentsStr.GetCharArray().Num() * sizeof(TCHAR);
37     Объявляет — FUserFileContents FileContents((uint8*)FileContentsStr.GetCharArray().GetData(), ArrayLen);
39     Вызывает InitialFileStateFromConfig.Emplace(MoveTemp(Filename), MakeShared<const FUserFileContents>(MoveTemp(FileContents)))
```

<a id="sym-548606"></a>

## UE::Online::FUserFileNull::EnumerateFiles

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 44 · function

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileNull::EnumerateFiles(FUserFileEnumerateFiles::Params && InParams)
```

AST · строки 44–60

```
46 Объявляет — TOnlineAsyncOpRef<FUserFileEnumerateFiles> Op = GetOp<FUserFileEnumerateFiles>(MoveTemp(InParams));
47 Объявляет — const FUserFileEnumerateFiles::Params& Params = Op->GetParams();
49 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
51   Вызывает Op->SetError(Errors::InvalidUser())
52   Возвращает Op->GetHandle()
55 Объявляет — FUserState& UserState = GetUserState(Params.LocalAccountId);
56 Записывает в UserState.bEnumerated значение true
58 Вызывает Op->SetResult({})
59 Возвращает Op->GetHandle()
```

<a id="sym-548607"></a>

## UE::Online::FUserFileNull::GetEnumeratedFiles

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 62 · function

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileNull::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

AST · строки 62–79

```
64 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
66   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidUser())
69 Объявляет — FUserState& FileState = GetUserState(Params.LocalAccountId);
70 Если (!FileState.bEnumerated)
73   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidState())
76 Объявляет — FUserFileGetEnumeratedFiles::Result Result;
77 Вызывает FileState.Files.GenerateKeyArray(Result.Filenames)
78 Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(MoveTemp(Result))
```

<a id="sym-548608"></a>

## UE::Online::FUserFileNull::ReadFile

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 81 · function

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileNull::ReadFile(FUserFileReadFile::Params && InParams)
```

AST · строки 81–108

```
83 Объявляет — TOnlineAsyncOpRef<FUserFileReadFile> Op = GetOp<FUserFileReadFile>(MoveTemp(InParams));
84 Объявляет — const FUserFileReadFile::Params& Params = Op->GetParams();
86 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
88   Вызывает Op->SetError(Errors::InvalidUser())
89   Возвращает Op->GetHandle()
92 Если (Params.Filename.IsEmpty())
94   Вызывает Op->SetError(Errors::InvalidParams())
95   Возвращает Op->GetHandle()
98 Объявляет — FUserState& UserState = GetUserState(Params.LocalAccountId);
99 Объявляет — const FUserFileContentsRef* Found = UserState.Files.Find(Params.Filename);
100 Если (!Found)
102   Вызывает Op->SetError(Errors::NotFound())
103   Возвращает Op->GetHandle()
106 Вызывает Op->SetResult({*Found})
107 Возвращает Op->GetHandle()
```

<a id="sym-548609"></a>

## UE::Online::FUserFileNull::WriteFile

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 110 · function

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileNull::WriteFile(FUserFileWriteFile::Params && InParams)
```

AST · строки 110–131

```
112 Объявляет — TOnlineAsyncOpRef<FUserFileWriteFile> Op = GetOp<FUserFileWriteFile>(MoveTemp(InParams));
113 Объявляет — const FUserFileWriteFile::Params& Params = Op->GetParams();
115 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
117   Вызывает Op->SetError(Errors::InvalidUser())
118   Возвращает Op->GetHandle()
121 Если (Params.Filename.IsEmpty() || Params.FileContents.IsEmpty())
123   Вызывает Op->SetError(Errors::InvalidParams())
124   Возвращает Op->GetHandle()
127 Объявляет — FUserState& UserState = GetUserState(Params.LocalAccountId);
128 Вызывает UserState.Files.Emplace(Params.Filename, MakeShared<FUserFileContents>(Params.FileContents))
129 Вызывает Op->SetResult({})
130 Возвращает Op->GetHandle()
```

<a id="sym-548610"></a>

## UE::Online::FUserFileNull::CopyFile

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 133 · function

```
TOnlineAsyncOpHandle<FUserFileCopyFile> UE::Online::FUserFileNull::CopyFile(FUserFileCopyFile::Params && InParams)
```

AST · строки 133–161

```
135 Объявляет — TOnlineAsyncOpRef<FUserFileCopyFile> Op = GetOp<FUserFileCopyFile>(MoveTemp(InParams));
136 Объявляет — const FUserFileCopyFile::Params& Params = Op->GetParams();
138 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
140   Вызывает Op->SetError(Errors::InvalidUser())
141   Возвращает Op->GetHandle()
144 Если (Params.SourceFilename.IsEmpty() || Params.TargetFilename.IsEmpty())
146   Вызывает Op->SetError(Errors::InvalidParams())
147   Возвращает Op->GetHandle()
150 Объявляет — FUserState& UserState = GetUserState(Params.LocalAccountId);
151 Объявляет — const FUserFileContentsRef* SourceFile = UserState.Files.Find(Params.SourceFilename);
152 Если (!SourceFile)
154   Вызывает Op->SetError(Errors::NotFound())
155   Возвращает Op->GetHandle()
158 Вызывает UserState.Files.Emplace(Params.TargetFilename, *SourceFile)
159 Вызывает Op->SetResult({})
160 Возвращает Op->GetHandle()
```

<a id="sym-548611"></a>

## UE::Online::FUserFileNull::DeleteFile

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 163 · function

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileNull::DeleteFile(FUserFileDeleteFile::Params && InParams)
```

AST · строки 163–190

```
165 Объявляет — TOnlineAsyncOpRef<FUserFileDeleteFile> Op = GetOp<FUserFileDeleteFile>(MoveTemp(InParams));
166 Объявляет — const FUserFileDeleteFile::Params& Params = Op->GetParams();
168 Если (!Services.Get<FAuthNull>()->IsLoggedIn(Params.LocalAccountId))
170   Вызывает Op->SetError(Errors::InvalidUser())
171   Возвращает Op->GetHandle()
174 Если (Params.Filename.IsEmpty())
176   Вызывает Op->SetError(Errors::InvalidParams())
177   Возвращает Op->GetHandle()
180 Объявляет — FUserState& UserState = GetUserState(Params.LocalAccountId);
181 Объявляет — const bool bRemoved = UserState.Files.Remove(Params.Filename) != 0;
182 Если (!bRemoved)
184   Вызывает Op->SetError(Errors::NotFound())
185   Возвращает Op->GetHandle()
188 Вызывает Op->SetResult({})
189 Возвращает Op->GetHandle()
```

<a id="sym-548612"></a>

## UE::Online::FUserFileNull::GetUserState

Plugins/Online/OnlineServicesNull/Source/Private/Online/UserFileNull.cpp, строка 192 · function

```
FUserFileNull::FUserState & UE::Online::FUserFileNull::GetUserState(const FAccountId AccountId)
```

Границы Ctags · строки 192–204

```
194 Вызывает check(AccountId.IsValid())
196 Объявляет — FUserState* FileState = UserStates.Find(AccountId);
197 Если (!FileState)
199   Записывает в FileState значение &UserStates.Emplace(AccountId)
200   Записывает в FileState->Files значение InitialFileStateFromConfig
203 Возвращает *FileState
```

<a id="sym-548613"></a>

## UE::Online::FAchievementsNull::FAchievementsNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 32 · prototype

```
UE_API UE::Online::FAchievementsNull::FAchievementsNull(FOnlineServicesNull & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548495)

<a id="sym-548614"></a>

## UE::Online::FAchievementsNull::UpdateConfig

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 35 · prototype

```
UE_API void UE::Online::FAchievementsNull::UpdateConfig()
```

[Разбор связанной реализации](symbols-0549.md#sym-548496)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548615"></a>

## UE::Online::FAchievementsNull::QueryAchievementDefinitions

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 38 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsNull::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548497)

Комментарий исходника

```
IAchievements
```

<a id="sym-548616"></a>

## UE::Online::FAchievementsNull::GetAchievementIds

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 39 · prototype

```
UE_API TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsNull::GetAchievementIds(FGetAchievementIds::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548498)

<a id="sym-548617"></a>

## UE::Online::FAchievementsNull::GetAchievementDefinition

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 40 · prototype

```
UE_API TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsNull::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548499)

<a id="sym-548618"></a>

## UE::Online::FAchievementsNull::QueryAchievementStates

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 41 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsNull::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548500)

<a id="sym-548619"></a>

## UE::Online::FAchievementsNull::GetAchievementState

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 42 · prototype

```
UE_API TOnlineResult<FGetAchievementState> UE::Online::FAchievementsNull::GetAchievementState(FGetAchievementState::Params && Params) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548501)

<a id="sym-548620"></a>

## UE::Online::FAchievementsNull::UnlockAchievements

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 43 · prototype

```
UE_API TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::FAchievementsNull::UnlockAchievements(FUnlockAchievements::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548502)

<a id="sym-548621"></a>

## UE::Online::FAchievementsNull::DisplayAchievementUI

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 44 · prototype

```
UE_API TOnlineResult<FDisplayAchievementUI> UE::Online::FAchievementsNull::DisplayAchievementUI(FDisplayAchievementUI::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548503)

<a id="sym-548622"></a>

## UE::Online::FAchievementsNull::FindAchievementDefinition

Plugins/Online/OnlineServicesNull/Source/Public/Online/AchievementsNull.h, строка 54 · prototype

```
UE_API const FAchievementDefinition * UE::Online::FAchievementsNull::FindAchievementDefinition(const FString & AchievementId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548504)

<a id="sym-548623"></a>

## UE::Online::FOnlineAccountIdRegistryNull::Get

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 20 · prototype

```
FOnlineAccountIdRegistryNull & UE::Online::FOnlineAccountIdRegistryNull::Get()
```

[Разбор связанной реализации](symbols-0549.md#sym-548521)

<a id="sym-548624"></a>

## UE::Online::FOnlineAccountIdRegistryNull::Find

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 22 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::Find(const FString & AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548522)

<a id="sym-548625"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FindOrAddAccountId

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 23 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::FindOrAddAccountId(const FString & AccountId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548523)

<a id="sym-548626"></a>

## UE::Online::FOnlineAccountIdRegistryNull::ToString

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 26 · prototype

```
FString UE::Online::FOnlineAccountIdRegistryNull::ToString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548524)

Комментарий исходника

```
Begin IOnlineAccountIdRegistry
```

<a id="sym-548627"></a>

## UE::Online::FOnlineAccountIdRegistryNull::ToLogString

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 27 · prototype

```
FString UE::Online::FOnlineAccountIdRegistryNull::ToLogString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548525)

<a id="sym-548628"></a>

## UE::Online::FOnlineAccountIdRegistryNull::ToReplicationData

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 28 · prototype

```
TArray<uint8> UE::Online::FOnlineAccountIdRegistryNull::ToReplicationData(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548526)

<a id="sym-548629"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FromReplicationData

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 29 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::FromReplicationData(const TArray<uint8> & ReplicationString)
```

[Разбор связанной реализации](symbols-0549.md#sym-548527)

<a id="sym-548630"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FromStringData

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 30 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryNull::FromStringData(const FString & StringData)
```

[Разбор связанной реализации](symbols-0549.md#sym-548528)

<a id="sym-548631"></a>

## UE::Online::FOnlineAccountIdRegistryNull::~FOnlineAccountIdRegistryNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 33 · prototype

```
UE::Online::FOnlineAccountIdRegistryNull::~FOnlineAccountIdRegistryNull()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548632"></a>

## UE::Online::FOnlineAccountIdRegistryNull::FOnlineAccountIdRegistryNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 36 · prototype

```
UE::Online::FOnlineAccountIdRegistryNull::FOnlineAccountIdRegistryNull()
```

[Разбор связанной реализации](symbols-0549.md#sym-548520)

<a id="sym-548633"></a>

## UE::Online::FAccountInfoRegistryNULL::~FAccountInfoRegistryNULL

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 53 · prototype

```
UE::Online::FAccountInfoRegistryNULL::~FAccountInfoRegistryNULL()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548634"></a>

## UE::Online::FAccountInfoRegistryNULL::Find

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 55 · prototype

```
UE_API TSharedPtr<FAccountInfoNull> UE::Online::FAccountInfoRegistryNULL::Find(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548508)

<a id="sym-548635"></a>

## UE::Online::FAccountInfoRegistryNULL::Find

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 56 · prototype

```
UE_API TSharedPtr<FAccountInfoNull> UE::Online::FAccountInfoRegistryNULL::Find(FAccountId AccountIdHandle) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548509)

<a id="sym-548636"></a>

## UE::Online::FAccountInfoRegistryNULL::Register

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 58 · prototype

```
UE_API void UE::Online::FAccountInfoRegistryNULL::Register(const TSharedRef<FAccountInfoNull> & UserAuthData)
```

[Разбор связанной реализации](symbols-0549.md#sym-548510)

<a id="sym-548637"></a>

## UE::Online::FAccountInfoRegistryNULL::Unregister

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 59 · prototype

```
UE_API void UE::Online::FAccountInfoRegistryNULL::Unregister(FAccountId AccountId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548511)

<a id="sym-548638"></a>

## UE::Online::FAuthNull::FAuthNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 67 · prototype

```
UE_API UE::Online::FAuthNull::FAuthNull(FOnlineServicesNull & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548512)

<a id="sym-548639"></a>

## UE::Online::FAuthNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 68 · prototype

```
UE_API void UE::Online::FAuthNull::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548513)

<a id="sym-548640"></a>

## UE::Online::FAuthNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 69 · prototype

```
UE_API void UE::Online::FAuthNull::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548514)

<a id="sym-548641"></a>

## UE::Online::FAuthNull::GetAccountInfoRegistry

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 72 · prototype

```
UE_API const FAccountInfoRegistry & UE::Online::FAuthNull::GetAccountInfoRegistry() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548515)

<a id="sym-548642"></a>

## UE::Online::FAuthNull::InitializeUsers

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 74 · prototype

```
UE_API void UE::Online::FAuthNull::InitializeUsers()
```

[Разбор связанной реализации](symbols-0549.md#sym-548516)

<a id="sym-548643"></a>

## UE::Online::FAuthNull::UninitializeUsers

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 75 · prototype

```
UE_API void UE::Online::FAuthNull::UninitializeUsers()
```

[Разбор связанной реализации](symbols-0549.md#sym-548518)

<a id="sym-548644"></a>

## UE::Online::FAuthNull::OnInputDeviceConnectionChange

Plugins/Online/OnlineServicesNull/Source/Public/Online/AuthNull.h, строка 76 · prototype

```
UE_API void UE::Online::FAuthNull::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548519)

<a id="sym-548645"></a>

## UE::Online::FLeaderboardsNull::FLeaderboardsNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/LeaderboardsNull.h, строка 32 · prototype

```
UE_API UE::Online::FLeaderboardsNull::FLeaderboardsNull(FOnlineServicesNull & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548531)

<a id="sym-548646"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesForUsers

Plugins/Online/OnlineServicesNull/Source/Public/Online/LeaderboardsNull.h, строка 35 · prototype

```
UE_API TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::FLeaderboardsNull::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548535)

Комментарий исходника

```
ILeaderboards
```

<a id="sym-548647"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesAroundRank

Plugins/Online/OnlineServicesNull/Source/Public/Online/LeaderboardsNull.h, строка 36 · prototype

```
UE_API TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::FLeaderboardsNull::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548538)

<a id="sym-548648"></a>

## UE::Online::FLeaderboardsNull::ReadEntriesAroundUser

Plugins/Online/OnlineServicesNull/Source/Public/Online/LeaderboardsNull.h, строка 37 · prototype

```
UE_API TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::FLeaderboardsNull::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548540)

<a id="sym-548649"></a>

## UE::Online::FLeaderboardsNull::WriteLeaderboardScores

Plugins/Online/OnlineServicesNull/Source/Public/Online/LeaderboardsNull.h, строка 40 · prototype

```
UE_API TOnlineAsyncOpHandle<FWriteLeaderboardScores> UE::Online::FLeaderboardsNull::WriteLeaderboardScores(FWriteLeaderboardScores::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548533)

Комментарий исходника

```
FLeaderboardsCommon
```

<a id="sym-548650"></a>

## UE::Online::FLobbyNull::FLobbyNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 19 · prototype

```
UE::Online::FLobbyNull::FLobbyNull()
```

[Разбор связанной реализации](symbols-0549.md#sym-548542)

<a id="sym-548651"></a>

## UE::Online::FLobbiesNull::FLobbiesNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 34 · prototype

```
UE::Online::FLobbiesNull::FLobbiesNull(FOnlineServicesNull & InServices)
```

[Разбор связанной реализации](symbols-0549.md#sym-548543)

<a id="sym-548652"></a>

## UE::Online::FLobbiesNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 36 · prototype

```
void UE::Online::FLobbiesNull::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548544)

<a id="sym-548653"></a>

## UE::Online::FLobbiesNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 37 · prototype

```
void UE::Online::FLobbiesNull::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548545)

<a id="sym-548654"></a>

## UE::Online::FLobbiesNull::Tick

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 38 · prototype

```
void UE::Online::FLobbiesNull::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0549.md#sym-548546)

<a id="sym-548655"></a>

## UE::Online::FLobbiesNull::CreateLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 40 · prototype

```
TOnlineAsyncOpHandle<FCreateLobby> UE::Online::FLobbiesNull::CreateLobby(FCreateLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548547)

<a id="sym-548656"></a>

## UE::Online::FLobbiesNull::FindLobbies

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 41 · prototype

```
TOnlineAsyncOpHandle<FFindLobbies> UE::Online::FLobbiesNull::FindLobbies(FFindLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548548)

<a id="sym-548657"></a>

## UE::Online::FLobbiesNull::JoinLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 42 · prototype

```
TOnlineAsyncOpHandle<FJoinLobby> UE::Online::FLobbiesNull::JoinLobby(FJoinLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548549)

<a id="sym-548658"></a>

## UE::Online::FLobbiesNull::LeaveLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 43 · prototype

```
TOnlineAsyncOpHandle<FLeaveLobby> UE::Online::FLobbiesNull::LeaveLobby(FLeaveLobby::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548550)

<a id="sym-548659"></a>

## UE::Online::FLobbiesNull::GetJoinedLobbies

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 44 · prototype

```
TOnlineResult<FGetJoinedLobbies> UE::Online::FLobbiesNull::GetJoinedLobbies(FGetJoinedLobbies::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548561)

<a id="sym-548660"></a>

## UE::Online::FLobbiesNull::NeedsToAdvertise

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 47 · prototype

```
bool UE::Online::FLobbiesNull::NeedsToAdvertise()
```

[Разбор связанной реализации](symbols-0549.md#sym-548553)

Комментарий исходника

```
LAN
```

<a id="sym-548661"></a>

## UE::Online::FLobbiesNull::IsSessionJoinable

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 48 · prototype

```
bool UE::Online::FLobbiesNull::IsSessionJoinable(const TSharedRef<FLobbyNull> & Session) const
```

Реализация для этой записи пока не установлена.

<a id="sym-548662"></a>

## UE::Online::FLobbiesNull::UpdateLANStatus

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 49 · prototype

```
uint32 UE::Online::FLobbiesNull::UpdateLANStatus()
```

[Разбор связанной реализации](symbols-0549.md#sym-548554)

<a id="sym-548663"></a>

## UE::Online::FLobbiesNull::JoinLANSession

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 50 · prototype

```
uint32 UE::Online::FLobbiesNull::JoinLANSession(int32 PlayerNum,TSharedRef<FLobbyNull> & Lobby)
```

Реализация для этой записи пока не установлена.

<a id="sym-548664"></a>

## UE::Online::FLobbiesNull::FindLANSession

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 51 · prototype

```
uint32 UE::Online::FLobbiesNull::FindLANSession()
```

[Разбор связанной реализации](symbols-0549.md#sym-548552)

<a id="sym-548665"></a>

## UE::Online::FLobbiesNull::FinalizeLANSearch

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 52 · prototype

```
uint32 UE::Online::FLobbiesNull::FinalizeLANSearch()
```

[Разбор связанной реализации](symbols-0549.md#sym-548559)

<a id="sym-548666"></a>

## UE::Online::FLobbiesNull::AppendLobbyToPacket

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 53 · prototype

```
void UE::Online::FLobbiesNull::AppendLobbyToPacket(FNboSerializeToBuffer & Packet,const TSharedRef<FLobbyNull> & Lobby)
```

[Разбор связанной реализации](symbols-0549.md#sym-548555)

<a id="sym-548667"></a>

## UE::Online::FLobbiesNull::ReadLobbyFromPacket

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 55 · prototype

```
void UE::Online::FLobbiesNull::ReadLobbyFromPacket(FNboSerializeFromBuffer & Packet,const TSharedRef<FLobbyNull> & Session)
```

[Разбор связанной реализации](symbols-0549.md#sym-548557)

Комментарий исходника

```
void AppendSessionSettingsToPacket(class FNboSerializeToBufferNull& Packet, FOnlineSessionSettings* SessionSettings);
```

<a id="sym-548668"></a>

## UE::Online::FLobbiesNull::OnValidQueryPacketReceived

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 57 · prototype

```
void UE::Online::FLobbiesNull::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

[Разбор связанной реализации](symbols-0549.md#sym-548556)

Комментарий исходника

```
void ReadSettingsFromPacket(class FNboSerializeFromBufferNull& Packet, FOnlineSessionSettings& SessionSettings);
```

<a id="sym-548669"></a>

## UE::Online::FLobbiesNull::OnValidResponsePacketReceived

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 58 · prototype

```
void UE::Online::FLobbiesNull::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

[Разбор связанной реализации](symbols-0549.md#sym-548558)

<a id="sym-548670"></a>

## UE::Online::FLobbiesNull::OnLANSearchTimeout

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 59 · prototype

```
void UE::Online::FLobbiesNull::OnLANSearchTimeout()
```

[Разбор связанной реализации](symbols-0549.md#sym-548560)

<a id="sym-548671"></a>

## UE::Online::FLobbiesNull::CreateNamedLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 73 · prototype

```
TSharedRef<FLobbyNull> UE::Online::FLobbiesNull::CreateNamedLobby(const FCreateLobby::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548551)

Комментарий исходника

```
Lobby list management
```

<a id="sym-548672"></a>

## UE::Online::FLobbiesNull::GetNamedLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 75 · function

```
TSharedPtr<const FLobbyNull> UE::Online::FLobbiesNull::GetNamedLobby(const FName & LobbyName) const
```

AST · строки 75–86

```
77 Объявляет — const TSharedRef<FLobbyNull>* Lobby = NamedLobbies.Find(LobbyName);
78 Если (Lobby)
80   Возвращает *Lobby
82 Иначе
84   Возвращает nullptr
```

<a id="sym-548673"></a>

## UE::Online::FLobbiesNull::GetNamedLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 88 · function

```
TSharedPtr<FLobbyNull> UE::Online::FLobbiesNull::GetNamedLobby(const FName & LobbyName)
```

AST · строки 88–99

```
90 Объявляет — TSharedRef<FLobbyNull>* Lobby = NamedLobbies.Find(LobbyName);
91 Если (Lobby)
93   Возвращает *Lobby
95 Иначе
97   Возвращает nullptr
```

<a id="sym-548674"></a>

## UE::Online::FLobbiesNull::GetLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 101 · function

```
TSharedPtr<FLobbyNull> UE::Online::FLobbiesNull::GetLobby(const FLobbyId LobbyId)
```

AST · строки 101–112

```
103 Объявляет — TSharedRef<FLobbyNull>* Lobby = AllLobbies.Find(LobbyId);
104 Если (Lobby)
106   Возвращает *Lobby
108 Иначе
110   Возвращает nullptr
```

<a id="sym-548675"></a>

## UE::Online::FLobbiesNull::AddNamedLobby

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 114 · function

```
void UE::Online::FLobbiesNull::AddNamedLobby(const TSharedRef<FLobbyNull> & Lobby,FName Name)
```

AST · строки 114–120

```
117 Вызывает NamedLobbies.Add(Name, Lobby)
118 Вызывает AllLobbies.Add(Lobby->Data->LobbyId, Lobby)
119 Записывает в Lobby->Data->LocalName значение Name
```

<a id="sym-548676"></a>

## UE::Online::FLobbiesNull::RemoveLobbyFromRef

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 123 · function

```
bool UE::Online::FLobbiesNull::RemoveLobbyFromRef(const TSharedRef<FLobbyNull> & Lobby)
```

Возвращает результат RemoveLobbyFromName с аргументами Lobby->Data->LocalName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает RemoveLobbyFromName(Lobby->Data->LocalName)
```

<a id="sym-548677"></a>

## UE::Online::FLobbiesNull::RemoveLobbyFromId

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 129 · function

```
bool UE::Online::FLobbiesNull::RemoveLobbyFromId(const FLobbyId & LobbyId)
```

AST · строки 129–139

```
131 Объявляет — TSharedPtr<FLobbyNull> Lobby = GetLobby(LobbyId);
132 Если (Lobby)
134   Объявляет — int32 NumRemoved = NamedLobbies.Remove(Lobby->Data->LocalName);
135   Вызывает AllLobbies.Remove(LobbyId)
136   Возвращает NumRemoved > 0
138 Возвращает false
```

<a id="sym-548678"></a>

## UE::Online::FLobbiesNull::RemoveLobbyFromName

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbiesNull.h, строка 142 · function

```
bool UE::Online::FLobbiesNull::RemoveLobbyFromName(const FName & Name)
```

AST · строки 142–152

```
144 Объявляет — TSharedPtr<FLobbyNull> Lobby = GetNamedLobby(Name);
145 Если (Lobby)
147   Вызывает NamedLobbies.Remove(Name)
148   Вызывает AllLobbies.Remove(Lobby->Data->LobbyId)
149   Возвращает true
151 Возвращает false
```

<a id="sym-548679"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::Get

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 13 · prototype

```
FOnlineLobbyIdRegistryNull & UE::Online::FOnlineLobbyIdRegistryNull::Get()
```

[Разбор связанной реализации](symbols-0549.md#sym-548562)

<a id="sym-548680"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::Find

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 15 · prototype

```
const FLobbyId * UE::Online::FOnlineLobbyIdRegistryNull::Find(FString LobbyIdStr)
```

[Разбор связанной реализации](symbols-0549.md#sym-548563)

<a id="sym-548681"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::FindOrAdd

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 16 · prototype

```
FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::FindOrAdd(FString LobbyIdStr)
```

[Разбор связанной реализации](symbols-0549.md#sym-548564)

<a id="sym-548682"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::GetNext

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 17 · prototype

```
FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::GetNext()
```

[Разбор связанной реализации](symbols-0549.md#sym-548565)

<a id="sym-548683"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::ToString

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 20 · prototype

```
FString UE::Online::FOnlineLobbyIdRegistryNull::ToString(const FLobbyId & LobbyId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548567)

Комментарий исходника

```
Begin IOnlineAccountIdRegistry
```

<a id="sym-548684"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::ToLogString

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 21 · prototype

```
FString UE::Online::FOnlineLobbyIdRegistryNull::ToLogString(const FLobbyId & LobbyId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548568)

<a id="sym-548685"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::ToReplicationData

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 22 · prototype

```
TArray<uint8> UE::Online::FOnlineLobbyIdRegistryNull::ToReplicationData(const FLobbyId & LobbyId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548569)

<a id="sym-548686"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::FromReplicationData

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 23 · prototype

```
FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::FromReplicationData(const TArray<uint8> & ReplicationString)
```

[Разбор связанной реализации](symbols-0549.md#sym-548570)

<a id="sym-548687"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::FromStringData

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 24 · prototype

```
FLobbyId UE::Online::FOnlineLobbyIdRegistryNull::FromStringData(const FString & StringData)
```

[Разбор связанной реализации](symbols-0549.md#sym-548571)

<a id="sym-548688"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::~FOnlineLobbyIdRegistryNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 27 · prototype

```
UE::Online::FOnlineLobbyIdRegistryNull::~FOnlineLobbyIdRegistryNull()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548689"></a>

## UE::Online::FOnlineLobbyIdRegistryNull::GetInternal

Plugins/Online/OnlineServicesNull/Source/Public/Online/LobbyRegistryNull.h, строка 31 · prototype

```
const FString * UE::Online::FOnlineLobbyIdRegistryNull::GetInternal(const FLobbyId & LobbyId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548566)

Комментарий исходника

```
TODO use TOnlineBasicIdRegistry
```

<a id="sym-548690"></a>

## UE::Online::NboSerializerNullSvc::SerializeToBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 22 · function

```
void UE::Online::NboSerializerNullSvc::SerializeToBuffer(FNboSerializeToBuffer & Ar,const FAccountId & UniqueId)
```

AST · строки 22–27

```
24 Объявляет — TArray<uint8> Data = FOnlineAccountIdRegistryNull::Get().ToReplicationData(UniqueId);
25 Операция — Ar << Data.Num()
26 Вызывает Ar.WriteBinary(Data.GetData(), Data.Num())
```

<a id="sym-548691"></a>

## UE::Online::NboSerializerNullSvc::SerializeToBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 29 · function

```
void UE::Online::NboSerializerNullSvc::SerializeToBuffer(FNboSerializeToBuffer & Ar,const FOnlineSessionId & SessionId)
```

AST · строки 29–34

```
31 Объявляет — TArray<uint8> Data = FOnlineSessionIdRegistryNull::Get().ToReplicationData(SessionId);
32 Операция — Ar << Data.Num()
33 Вызывает Ar.WriteBinary(Data.GetData(), Data.Num())
```

<a id="sym-548692"></a>

## UE::Online::NboSerializerNullSvc::SerializeToBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 36 · function

```
void UE::Online::NboSerializerNullSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionMemberIdsSet & SessionMembersSet)
```

AST · строки 36–44

```
38 Операция — Packet << SessionMembersSet.Num()
40 Перебор — for (const FAccountId& SessionMember : SessionMembersSet)
42   Вызывает SerializeToBuffer(Packet, SessionMember)
```

<a id="sym-548693"></a>

## UE::Online::NboSerializerNullSvc::SerializeToBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 46 · function

```
void UE::Online::NboSerializerNullSvc::SerializeToBuffer(FNboSerializeToBuffer & Ar,const TMap<FSchemaAttributeId,FSchemaVariant> & Map)
```

AST · строки 46–54

```
48 Операция — Ar << Map.Num()
49 Перебор — for (const TPair<FSchemaAttributeId, FSchemaVariant>& Pair : Map)
51   Операция — Ar << Pair.Key
52   Вызывает NboSerializerCommonSvc::SerializeToBuffer(Ar, Pair.Value)
```

<a id="sym-548694"></a>

## UE::Online::NboSerializerNullSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 58 · function

```
void UE::Online::NboSerializerNullSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Ar,FAccountId & UniqueId)
```

AST · строки 58–66

```
60 Объявляет — TArray<uint8> Data;
61 Объявляет — int32 Size;
62 Операция — Ar >> Size
63 Вызывает Ar.ReadBinaryArray(Data, Size)
65 Записывает в UniqueId значение FOnlineAccountIdRegistryNull::Get().FromReplicationData(Data)
```

<a id="sym-548695"></a>

## UE::Online::NboSerializerNullSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 68 · function

```
void UE::Online::NboSerializerNullSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Ar,FOnlineSessionId & SessionId)
```

AST · строки 68–76

```
70 Объявляет — TArray<uint8> Data;
71 Объявляет — int32 Size;
72 Операция — Ar >> Size
73 Вызывает Ar.ReadBinaryArray(Data, Size)
75 Записывает в SessionId значение FOnlineSessionIdRegistryNull::Get().FromReplicationData(Data)
```

<a id="sym-548696"></a>

## UE::Online::NboSerializerNullSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 78 · function

```
void UE::Online::NboSerializerNullSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionMemberIdsSet & SessionMembersSet)
```

AST · строки 78–90

```
80 Объявляет — int32 NumEntries = 0;
81 Операция — Packet >> NumEntries
83 Цикл — for (int32 Index = 0; Index < NumEntries; ++Index)
85   Объявляет — FAccountId Key;
86   Вызывает SerializeFromBuffer(Packet, Key)
88   Вызывает SessionMembersSet.Emplace(Key)
```

<a id="sym-548697"></a>

## UE::Online::NboSerializerNullSvc::SerializeFromBuffer

Plugins/Online/OnlineServicesNull/Source/Public/Online/NboSerializerNullSvc.h, строка 92 · function

```
void UE::Online::NboSerializerNullSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Ar,TMap<FSchemaAttributeId,FSchemaVariant> & Map)
```

AST · строки 92–104

```
94 Объявляет — int32 Size;
95 Операция — Ar >> Size
96 Цикл — for (int i = 0; i < Size; i++)
98   Объявляет — FSchemaAttributeId LobbyAttributeId;
99   Объявляет — FSchemaVariant LobbyData;
100   Операция — Ar >> LobbyAttributeId
101   Вызывает NboSerializerCommonSvc::SerializeFromBuffer(Ar, LobbyData)
102   Вызывает Map.Emplace(MoveTemp(LobbyAttributeId), MoveTemp(LobbyData))
```

<a id="sym-548698"></a>

## UE::Online::FOnlineServicesNull::FOnlineServicesNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNull.h, строка 16 · prototype

```
UE_API UE::Online::FOnlineServicesNull::FOnlineServicesNull(FName InInstanceName,FName InInstanceConfigName)
```

[Разбор связанной реализации](symbols-0549.md#sym-548572)

<a id="sym-548699"></a>

## UE::Online::FOnlineServicesNull::RegisterComponents

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNull.h, строка 17 · prototype

```
UE_API void UE::Online::FOnlineServicesNull::RegisterComponents()
```

[Разбор связанной реализации](symbols-0549.md#sym-548573)

<a id="sym-548700"></a>

## UE::Online::FOnlineServicesNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNull.h, строка 18 · prototype

```
UE_API void UE::Online::FOnlineServicesNull::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548576)

<a id="sym-548701"></a>

## UE::Online::FOnlineServicesNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNull.h, строка 19 · prototype

```
UE_API void UE::Online::FOnlineServicesNull::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548574)

<a id="sym-548702"></a>

## UE::Online::FOnlineServicesNull::GetResolvedConnectString

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNull.h, строка 20 · prototype

```
UE_API TOnlineResult<FGetResolvedConnectString> UE::Online::FOnlineServicesNull::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548575)

<a id="sym-548703"></a>

## UE::Online::FOnlineServicesNull::GetServicesProvider

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNull.h, строка 21 · function

```
EOnlineServices UE::Online::FOnlineServicesNull::GetServicesProvider() const
```

AST · строки 21–21

```
21 Возвращает EOnlineServices::Null
```

<a id="sym-548704"></a>

## UE::Online::FOnlineServicesNullModule::GetRegistryPriority

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNullModule.h, строка 12 · prototype

```
int UE::Online::FOnlineServicesNullModule::GetRegistryPriority()
```

[Разбор связанной реализации](symbols-0549.md#sym-548579)

<a id="sym-548705"></a>

## UE::Online::FOnlineServicesNullModule::StartupModule

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNullModule.h, строка 16 · prototype

```
void UE::Online::FOnlineServicesNullModule::StartupModule()
```

[Разбор связанной реализации](symbols-0549.md#sym-548580)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-548706"></a>

## UE::Online::FOnlineServicesNullModule::ShutdownModule

Plugins/Online/OnlineServicesNull/Source/Public/Online/OnlineServicesNullModule.h, строка 17 · prototype

```
void UE::Online::FOnlineServicesNullModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0549.md#sym-548581)

<a id="sym-548707"></a>

## UE::Online::FPresenceNull::FPresenceNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/PresenceNull.h, строка 15 · prototype

```
UE::Online::FPresenceNull::FPresenceNull(FOnlineServicesNull & InServices)
```

[Разбор связанной реализации](symbols-0549.md#sym-548583)

<a id="sym-548708"></a>

## UE::Online::FPresenceNull::Initialize

Plugins/Online/OnlineServicesNull/Source/Public/Online/PresenceNull.h, строка 17 · prototype

```
void UE::Online::FPresenceNull::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548584)

<a id="sym-548709"></a>

## UE::Online::FPresenceNull::PreShutdown

Plugins/Online/OnlineServicesNull/Source/Public/Online/PresenceNull.h, строка 18 · prototype

```
void UE::Online::FPresenceNull::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548585)

<a id="sym-548710"></a>

## UE::Online::FPresenceNull::QueryPresence

Plugins/Online/OnlineServicesNull/Source/Public/Online/PresenceNull.h, строка 20 · prototype

```
TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceNull::QueryPresence(FQueryPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548586)

<a id="sym-548711"></a>

## UE::Online::FPresenceNull::GetCachedPresence

Plugins/Online/OnlineServicesNull/Source/Public/Online/PresenceNull.h, строка 21 · prototype

```
TOnlineResult<FGetCachedPresence> UE::Online::FPresenceNull::GetCachedPresence(FGetCachedPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548588)

<a id="sym-548712"></a>

## UE::Online::FPresenceNull::UpdatePresence

Plugins/Online/OnlineServicesNull/Source/Public/Online/PresenceNull.h, строка 22 · prototype

```
TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceNull::UpdatePresence(FUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548589)

<a id="sym-548713"></a>

## UE::Online::FPresenceNull::PartialUpdatePresence

Plugins/Online/OnlineServicesNull/Source/Public/Online/PresenceNull.h, строка 23 · prototype

```
TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceNull::PartialUpdatePresence(FPartialUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548591)

<a id="sym-548714"></a>

## UE::Online::FOnlineSessionIdRegistryNull::Get

Plugins/Online/OnlineServicesNull/Source/Public/Online/SessionsNull.h, строка 13 · prototype

```
FOnlineSessionIdRegistryNull & UE::Online::FOnlineSessionIdRegistryNull::Get()
```

[Разбор связанной реализации](symbols-0549.md#sym-548594)

<a id="sym-548715"></a>

## UE::Online::FOnlineSessionIdRegistryNull::FOnlineSessionIdRegistryNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/SessionsNull.h, строка 16 · prototype

```
UE::Online::FOnlineSessionIdRegistryNull::FOnlineSessionIdRegistryNull()
```

[Разбор связанной реализации](symbols-0549.md#sym-548593)

<a id="sym-548716"></a>

## UE::Online::FSessionsNull::FSessionsNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/SessionsNull.h, строка 26 · prototype

```
UE::Online::FSessionsNull::FSessionsNull(FOnlineServicesNull & InServices)
```

[Разбор связанной реализации](symbols-0549.md#sym-548595)

<a id="sym-548717"></a>

## UE::Online::FSessionsNull::~FSessionsNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/SessionsNull.h, строка 27 · prototype

```
UE::Online::FSessionsNull::~FSessionsNull()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-548718"></a>

## UE::Online::FSessionsNull::AppendSessionToPacket

Plugins/Online/OnlineServicesNull/Source/Public/Online/SessionsNull.h, строка 31 · prototype

```
void UE::Online::FSessionsNull::AppendSessionToPacket(FNboSerializeToBuffer & Packet,const FSessionLAN & Session)
```

[Разбор связанной реализации](symbols-0549.md#sym-548596)

Комментарий исходника

```
FSessionsLAN
```

<a id="sym-548719"></a>

## UE::Online::FSessionsNull::ReadSessionFromPacket

Plugins/Online/OnlineServicesNull/Source/Public/Online/SessionsNull.h, строка 32 · prototype

```
void UE::Online::FSessionsNull::ReadSessionFromPacket(FNboSerializeFromBuffer & Packet,FSessionLAN & Session)
```

[Разбор связанной реализации](symbols-0549.md#sym-548597)

<a id="sym-548720"></a>

## UE::Online::FStatsNull::FStatsNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/StatsNull.h, строка 18 · prototype

```
UE_API UE::Online::FStatsNull::FStatsNull(FOnlineServicesNull & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548598)

<a id="sym-548721"></a>

## UE::Online::FTitleFileNull::FTitleFileNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/TitleFileNull.h, строка 19 · prototype

```
UE_API UE::Online::FTitleFileNull::FTitleFileNull(FOnlineServicesNull & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548599)

<a id="sym-548722"></a>

## UE::Online::FTitleFileNull::UpdateConfig

Plugins/Online/OnlineServicesNull/Source/Public/Online/TitleFileNull.h, строка 22 · prototype

```
UE_API void UE::Online::FTitleFileNull::UpdateConfig()
```

[Разбор связанной реализации](symbols-0549.md#sym-548600)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548723"></a>

## UE::Online::FTitleFileNull::EnumerateFiles

Plugins/Online/OnlineServicesNull/Source/Public/Online/TitleFileNull.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileNull::EnumerateFiles(FTitleFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548601)

Комментарий исходника

```
ITitleFile
```

<a id="sym-548724"></a>

## UE::Online::FTitleFileNull::GetEnumeratedFiles

Plugins/Online/OnlineServicesNull/Source/Public/Online/TitleFileNull.h, строка 26 · prototype

```
UE_API TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileNull::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548602)

<a id="sym-548725"></a>

## UE::Online::FTitleFileNull::ReadFile

Plugins/Online/OnlineServicesNull/Source/Public/Online/TitleFileNull.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileNull::ReadFile(FTitleFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548603)

<a id="sym-548726"></a>

## UE::Online::FUserFileNull::FUserFileNull

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 19 · prototype

```
UE_API UE::Online::FUserFileNull::FUserFileNull(FOnlineServicesNull & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548604)

<a id="sym-548727"></a>

## UE::Online::FUserFileNull::UpdateConfig

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 22 · prototype

```
UE_API void UE::Online::FUserFileNull::UpdateConfig()
```

[Разбор связанной реализации](symbols-0549.md#sym-548605)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-548728"></a>

## UE::Online::FUserFileNull::EnumerateFiles

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileNull::EnumerateFiles(FUserFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548606)

Комментарий исходника

```
IUserFile
```

<a id="sym-548729"></a>

## UE::Online::FUserFileNull::GetEnumeratedFiles

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 26 · prototype

```
UE_API TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileNull::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548607)

<a id="sym-548730"></a>

## UE::Online::FUserFileNull::ReadFile

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileNull::ReadFile(FUserFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548608)

<a id="sym-548731"></a>

## UE::Online::FUserFileNull::WriteFile

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 28 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileNull::WriteFile(FUserFileWriteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548609)

<a id="sym-548732"></a>

## UE::Online::FUserFileNull::CopyFile

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 29 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileCopyFile> UE::Online::FUserFileNull::CopyFile(FUserFileCopyFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548610)

<a id="sym-548733"></a>

## UE::Online::FUserFileNull::DeleteFile

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 30 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileNull::DeleteFile(FUserFileDeleteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548611)

<a id="sym-548734"></a>

## UE::Online::FUserFileNull::GetUserState

Plugins/Online/OnlineServicesNull/Source/Public/Online/UserFileNull.h, строка 42 · prototype

```
UE_API FUserState & UE::Online::FUserFileNull::GetUserState(const FAccountId AccountId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548612)

<a id="sym-548735"></a>

## UE::Online::FAchievementsOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 17 · function

```
void UE::Online::FAchievementsOSSAdapter::Initialize()
```

Передаёт управление Super::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Super::Initialize()
```

<a id="sym-548736"></a>

## UE::Online::FAchievementsOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 22 · function

```
void UE::Online::FAchievementsOSSAdapter::PostInitialize()
```

AST · строки 22–42

```
24 Вызывает Super::PostInitialize()
26 Объявляет — IOnlineSubsystem& SubsystemV1 = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem();
28 Записывает в AchievementsInterface значение SubsystemV1.GetAchievementsInterface()
29 Вызывает check(AchievementsInterface)
31 Записывает в ExternalUIInterface значение SubsystemV1.GetExternalUIInterface()
33 Вызывает AchievementsInterface->AddOnAchievementUnlockedDelegate_Handle(FOnAchievementUnlockedDelegate::CreateLambda([this](const FUniqueNetId& LocalUserIdV1, const FString& AchievementId) { const FAccountId LocalUserIdV2 = Services.Get<FAuthOSSAdapter>()->GetAccountId(LocalUserIdV1.AsShared()); FAchievementStateUpdated AchievementStateUpdated; AchievementStateUpdated.LocalAccountId = LocalUserIdV2; AchievementStateUpdated.AchievementIds = { AchievementId }; OnAchievementStateUpdatedEvent.Broadcast(MoveTemp(AchievementStateUpdated)); }))
```

<a id="sym-548737"></a>

## UE::Online::FAchievementsOSSAdapter::PostInitialize::__anonb2b30e190102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 34 · function

```
UE::Online::FAchievementsOSSAdapter::PostInitialize::__anonb2b30e190102(const FUniqueNetId& LocalUserIdV1, const FString& AchievementId)
```

Лямбда AST · строки 34–41

```
33 Захват лямбды — [this]
35 Объявляет — const FAccountId LocalUserIdV2 = Services.Get<FAuthOSSAdapter>()->GetAccountId(LocalUserIdV1.AsShared());
37 Объявляет — FAchievementStateUpdated AchievementStateUpdated;
38 Записывает в AchievementStateUpdated.LocalAccountId значение LocalUserIdV2
39 Записывает в AchievementStateUpdated.AchievementIds значение { AchievementId }
40 Вызывает OnAchievementStateUpdatedEvent.Broadcast(MoveTemp(AchievementStateUpdated))
```

<a id="sym-548738"></a>

## UE::Online::FAchievementsOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 44 · function

```
void UE::Online::FAchievementsOSSAdapter::PreShutdown()
```

AST · строки 44–49

```
46 Вызывает AchievementsInterface->ClearOnAchievementUnlockedDelegates(this)
48 Вызывает Super::PreShutdown()
```

<a id="sym-548739"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 51 · function

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

AST · строки 51–165

```
53 Объявляет — TOnlineAsyncOpRef<FQueryAchievementDefinitions> Op = GetOp<FQueryAchievementDefinitions>(MoveTemp(Params));
59 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryAchievementDefinitions>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); Promise.SetValue(); return Future; } if (AchievementDefinitions.IsSet()) { Op.SetResult({}); Promise.SetValue(); return Future; } AchievementsInterface->QueryAchievements(*LocalUserId, *MakeDelegateAdapter(this, [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()](const FUniqueNetId& LocalUserId, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { if (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> Op = WeakOp.Pin()) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); })); return Future; }) .Then([this](TOnlineAsyncOp<FQueryAchievementDefinitions>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return Future; } AchievementsInterface->QueryAchievementDescriptions(*LocalUserId, *MakeDelegateAdapter(this, [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()](const FUniqueNetId& LocalUserId, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { if (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> Op = WeakOp.Pin()) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); })); return Future; }) .Then([this](TOnlineAsyncOp<FQueryAchievementDefinitions>& Op) { const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return; } TArray<FOnlineAchievement> Achievements; EOnlineCachedResult::Type Result = AchievementsInterface->GetCachedAchievements(*LocalUserId, Achievements); if (Result != EOnlineCachedResult::Success) { Op.SetError(Errors::Unknown()); return; } FAchievementDefinitionMap Definitions; for (FOnlineAchievement& Achievement : Achievements) { FOnlineAchievementDesc AchievementDesc; Result = AchievementsInterface->GetCachedAchievementDescription(Achievement.Id, AchievementDesc); if (Result != EOnlineCachedResult::Success) { Op.SetError(Errors::Unknown()); return; } FAchievementDefinition Definition; Definition.AchievementId = Achievement.Id; Definition.UnlockedDisplayName = AchievementDesc.Title; Definition.UnlockedDescription = AchievementDesc.UnlockedDesc; Definition.LockedDisplayName = AchievementDesc.Title; Definition.LockedDescription = AchievementDesc.LockedDesc; Definition.bIsHidden = AchievementDesc.bIsHidden; Definitions.Emplace(MoveTemp(Achievement.Id), MoveTemp(Definition)); } AchievementDefinitions = MoveTemp(Definitions); Op.SetResult({}); }) .Enqueue(GetSerialQueue())
164 Возвращает Op->GetHandle()
```

<a id="sym-548740"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 60 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190202(TOnlineAsyncOp<FQueryAchievementDefinitions>& Op)
```

Лямбда AST · строки 60–92

```
59 Захват лямбды — [this]
61 Объявляет — TPromise<void> Promise;
62 Объявляет — TFuture<void> Future = Promise.GetFuture();
64 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId);
65 Если (!LocalUserId)
67   Вызывает Op.SetError(Errors::InvalidUser())
68   Вызывает Promise.SetValue()
69   Возвращает Future
72 Если (AchievementDefinitions.IsSet())
74   Вызывает Op.SetResult({})
75   Вызывает Promise.SetValue()
76   Возвращает Future
79 Вызывает AchievementsInterface->QueryAchievements(*LocalUserId, *MakeDelegateAdapter(this, [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()](const FUniqueNetId& LocalUserId, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { if (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> Op = WeakOp.Pin()) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); }))
91 Возвращает Future
```

<a id="sym-548741"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190202::__anonb2b30e190302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 80 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190202::__anonb2b30e190302(const FUniqueNetId& LocalUserId, const bool bWasSuccessful)
```

Лямбда AST · строки 80–89

```
79 Захват лямбды — [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()]
81 Если (!bWasSuccessful)
83   Если (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> Op = WeakOp.Pin())
85     Вызывает Op->SetError(Errors::Unknown())
88 Вызывает Promise.SetValue()
```

<a id="sym-548742"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 94 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190402(TOnlineAsyncOp<FQueryAchievementDefinitions>& Op)
```

Лямбда AST · строки 94–118

```
93 Захват лямбды — [this]
95 Объявляет — TPromise<void> Promise;
96 Объявляет — TFuture<void> Future = Promise.GetFuture();
98 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId);
99 Если (!LocalUserId)
101   Вызывает Op.SetError(Errors::InvalidUser())
102   Возвращает Future
105 Вызывает AchievementsInterface->QueryAchievementDescriptions(*LocalUserId, *MakeDelegateAdapter(this, [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()](const FUniqueNetId& LocalUserId, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { if (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> Op = WeakOp.Pin()) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); }))
117 Возвращает Future
```

<a id="sym-548743"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190402::__anonb2b30e190502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 106 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190402::__anonb2b30e190502(const FUniqueNetId& LocalUserId, const bool bWasSuccessful)
```

Лямбда AST · строки 106–115

```
105 Захват лямбды — [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()]
107 Если (!bWasSuccessful)
109   Если (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> Op = WeakOp.Pin())
111     Вызывает Op->SetError(Errors::Unknown())
114 Вызывает Promise.SetValue()
```

<a id="sym-548744"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 120 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions::__anonb2b30e190602(TOnlineAsyncOp<FQueryAchievementDefinitions>& Op)
```

Лямбда AST · строки 120–161

```
119 Захват лямбды — [this]
121 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId);
122 Если (!LocalUserId)
124   Вызывает Op.SetError(Errors::InvalidUser())
125   Завершает вызов без значения
128 Объявляет — TArray<FOnlineAchievement> Achievements;
129 Объявляет — EOnlineCachedResult::Type Result = AchievementsInterface->GetCachedAchievements(*LocalUserId, Achievements);
130 Если (Result != EOnlineCachedResult::Success)
132   Вызывает Op.SetError(Errors::Unknown())
133   Завершает вызов без значения
136 Объявляет — FAchievementDefinitionMap Definitions;
138 Перебор — for (FOnlineAchievement& Achievement : Achievements)
140   Объявляет — FOnlineAchievementDesc AchievementDesc;
141   Записывает в Result значение AchievementsInterface->GetCachedAchievementDescription(Achievement.Id, AchievementDesc)
142   Если (Result != EOnlineCachedResult::Success)
144     Вызывает Op.SetError(Errors::Unknown())
145     Завершает вызов без значения
148   Объявляет — FAchievementDefinition Definition;
149   Записывает в Definition.AchievementId значение Achievement.Id
150   Записывает в Definition.UnlockedDisplayName значение AchievementDesc.Title
151   Записывает в Definition.UnlockedDescription значение AchievementDesc.UnlockedDesc
152   Записывает в Definition.LockedDisplayName значение AchievementDesc.Title
153   Записывает в Definition.LockedDescription значение AchievementDesc.LockedDesc
154   Записывает в Definition.bIsHidden значение AchievementDesc.bIsHidden
156   Вызывает Definitions.Emplace(MoveTemp(Achievement.Id), MoveTemp(Definition))
159 Записывает в AchievementDefinitions значение MoveTemp(Definitions)
160 Вызывает Op.SetResult({})
```

<a id="sym-548745"></a>

## UE::Online::FAchievementsOSSAdapter::GetAchievementIds

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 167 · function

```
TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsOSSAdapter::GetAchievementIds(FGetAchievementIds::Params && Params)
```

AST · строки 167–184

```
169 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
170 Если (!LocalUserId)
172   Возвращает TOnlineResult<FGetAchievementIds>(Errors::InvalidUser())
175 Если (!AchievementDefinitions.IsSet())
178   Возвращает TOnlineResult<FGetAchievementIds>(Errors::InvalidState())
181 Объявляет — FGetAchievementIds::Result Result;
182 Вызывает AchievementDefinitions->GenerateKeyArray(Result.AchievementIds)
183 Возвращает TOnlineResult<FGetAchievementIds>(MoveTemp(Result))
```

<a id="sym-548746"></a>

## UE::Online::FAchievementsOSSAdapter::GetAchievementDefinition

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 186 · function

```
TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsOSSAdapter::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

AST · строки 186–207

```
188 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
189 Если (!LocalUserId)
191   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::InvalidUser())
194 Если (!AchievementDefinitions.IsSet())
197   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::InvalidState())
200 Объявляет — const FAchievementDefinition* AchievementDefinition = AchievementDefinitions->Find(Params.AchievementId);
201 Если (!AchievementDefinition)
203   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::NotFound())
206 Возвращает TOnlineResult<FGetAchievementDefinition>({ *AchievementDefinition })
```

<a id="sym-548747"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementStates

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 209 · function

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsOSSAdapter::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

AST · строки 209–281

```
211 Объявляет — TOnlineAsyncOpRef<FQueryAchievementStates> Op = GetOp<FQueryAchievementStates>(MoveTemp(Params));
213 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryAchievementStates>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); Promise.SetValue(); return Future; } if (!AchievementDefinitions.IsSet()) { // Call QueryAchievementDefinitions first Op.SetError(Errors::InvalidState()); Promise.SetValue(); return Future; } AchievementsInterface->QueryAchievements(*LocalUserId, *MakeDelegateAdapter(this, [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()](const FUniqueNetId& LocalUserId, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { if (TOnlineAsyncOpPtr<FQueryAchievementStates> Op = WeakOp.Pin()) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); })); return Future; }) .Then([this](TOnlineAsyncOp<FQueryAchievementStates>& Op) { const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return; } TArray<FOnlineAchievement> Achievements; EOnlineCachedResult::Type Result = AchievementsInterface->GetCachedAchievements(*LocalUserId, Achievements); if (Result != EOnlineCachedResult::Success) { Op.SetError(Errors::Unknown()); return; } FAchievementStateMap& LocalUserAchievementStates = AchievementStates.Emplace(Op.GetParams().LocalAccountId); for (FOnlineAchievement& Achievement : Achievements) { FAchievementState& AchievementState = LocalUserAchievementStates.Emplace(Achievement.Id); AchievementState.AchievementId = Achievement.Id; AchievementState.Progress = Achievement.Progress / 100.f; // AchievementState.UnlockTime left unset because this does not exist on per-user state, but on the common description... } Op.SetResult({}); OnAchievementStatesQueried(Op.GetParams().LocalAccountId); }) .Enqueue(GetSerialQueue())
280 Возвращает Op->GetHandle()
```

<a id="sym-548748"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementStates::__anonb2b30e190702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 214 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementStates::__anonb2b30e190702(TOnlineAsyncOp<FQueryAchievementStates>& Op)
```

Лямбда AST · строки 214–247

```
213 Захват лямбды — [this]
215 Объявляет — TPromise<void> Promise;
216 Объявляет — TFuture<void> Future = Promise.GetFuture();
218 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId);
219 Если (!LocalUserId)
221   Вызывает Op.SetError(Errors::InvalidUser())
222   Вызывает Promise.SetValue()
223   Возвращает Future
226 Если (!AchievementDefinitions.IsSet())
229   Вызывает Op.SetError(Errors::InvalidState())
230   Вызывает Promise.SetValue()
231   Возвращает Future
234 Вызывает AchievementsInterface->QueryAchievements(*LocalUserId, *MakeDelegateAdapter(this, [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()](const FUniqueNetId& LocalUserId, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { if (TOnlineAsyncOpPtr<FQueryAchievementStates> Op = WeakOp.Pin()) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); }))
246 Возвращает Future
```

<a id="sym-548749"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementStates::__anonb2b30e190702::__anonb2b30e190802

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 235 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementStates::__anonb2b30e190702::__anonb2b30e190802(const FUniqueNetId& LocalUserId, const bool bWasSuccessful)
```

Лямбда AST · строки 235–244

```
234 Захват лямбды — [this, Promise = MoveTemp(Promise), WeakOp = Op.AsWeak()]
236 Если (!bWasSuccessful)
238   Если (TOnlineAsyncOpPtr<FQueryAchievementStates> Op = WeakOp.Pin())
240     Вызывает Op->SetError(Errors::Unknown())
243 Вызывает Promise.SetValue()
```

<a id="sym-548750"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementStates::__anonb2b30e190902

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 249 · function

```
UE::Online::FAchievementsOSSAdapter::QueryAchievementStates::__anonb2b30e190902(TOnlineAsyncOp<FQueryAchievementStates>& Op)
```

Лямбда AST · строки 249–277

```
248 Захват лямбды — [this]
250 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId);
251 Если (!LocalUserId)
253   Вызывает Op.SetError(Errors::InvalidUser())
254   Завершает вызов без значения
257 Объявляет — TArray<FOnlineAchievement> Achievements;
258 Объявляет — EOnlineCachedResult::Type Result = AchievementsInterface->GetCachedAchievements(*LocalUserId, Achievements);
259 Если (Result != EOnlineCachedResult::Success)
261   Вызывает Op.SetError(Errors::Unknown())
262   Завершает вызов без значения
265 Объявляет — FAchievementStateMap& LocalUserAchievementStates = AchievementStates.Emplace(Op.GetParams().LocalAccountId);
267 Перебор — for (FOnlineAchievement& Achievement : Achievements)
269   Объявляет — FAchievementState& AchievementState = LocalUserAchievementStates.Emplace(Achievement.Id);
270   Записывает в AchievementState.AchievementId значение Achievement.Id
271   Записывает в AchievementState.Progress значение Achievement.Progress / 100.f
275 Вызывает Op.SetResult({})
276 Вызывает OnAchievementStatesQueried(Op.GetParams().LocalAccountId)
```

<a id="sym-548751"></a>

## UE::Online::FAchievementsOSSAdapter::GetAchievementState

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 283 · function

```
TOnlineResult<FGetAchievementState> UE::Online::FAchievementsOSSAdapter::GetAchievementState(FGetAchievementState::Params && Params) const
```

AST · строки 283–305

```
285 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
286 Если (!LocalUserId)
288   Возвращает TOnlineResult<FGetAchievementState>(Errors::InvalidUser())
291 Объявляет — const FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId);
292 Если (!LocalUserAchievementStates)
295   Возвращает TOnlineResult<FGetAchievementState>(Errors::InvalidState())
298 Объявляет — const FAchievementState* AchievementState = LocalUserAchievementStates->Find(Params.AchievementId);
299 Если (!AchievementState)
301   Возвращает TOnlineResult<FGetAchievementState>(Errors::NotFound())
304 Возвращает TOnlineResult<FGetAchievementState>({ *AchievementState })
```

<a id="sym-548752"></a>

## UE::Online::FAchievementsOSSAdapter::DisplayAchievementUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AchievementsOSSAdapter.cpp, строка 307 · function

```
TOnlineResult<FDisplayAchievementUI> UE::Online::FAchievementsOSSAdapter::DisplayAchievementUI(FDisplayAchievementUI::Params && Params)
```

AST · строки 307–332

```
309 Если (!ExternalUIInterface)
311   Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::NotImplemented())
314 Объявляет — const int LocalUserNum = Services.Get<FAuthOSSAdapter>()->GetLocalUserNum(Params.LocalAccountId);
315 Если (LocalUserNum == INDEX_NONE)
317   Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::InvalidUser())
320 Если (Params.AchievementId.IsEmpty())
322   Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::InvalidParams())
325 Объявляет — const bool bSuccess = ExternalUIInterface->ShowAchievementsUI(LocalUserNum);
326 Если (!bSuccess)
328   Возвращает TOnlineResult<FDisplayAchievementUI>(Errors::Unknown())
331 Возвращает TOnlineResult<FDisplayAchievementUI>(FDisplayAchievementUI::Result())
```

<a id="sym-548753"></a>

## UE::Online::__anon2b8fa5ef0111::TranslateLoginStatus

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 32 · function

```
ELoginStatus UE::Online::__anon2b8fa5ef0111::TranslateLoginStatus(::ELoginStatus::Type Status)
```

AST · строки 32–46

```
34 Выбор ветви — switch (Status)
36   Ветка ::ELoginStatus::NotLoggedIn
37     Возвращает ELoginStatus::NotLoggedIn
38   Ветка ::ELoginStatus::UsingLocalProfile
39     Возвращает ELoginStatus::UsingLocalProfile
40   Ветка ::ELoginStatus::LoggedIn
41     Возвращает ELoginStatus::LoggedIn
42   Ветка default
43     Вызывает checkNoEntry()
44     Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-548754"></a>

## UE::Online::ENUM_CLASS_FLAGS

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 57 · prototype

```
UE::Online::ENUM_CLASS_FLAGS(EExternalAuthTokenTranslationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-548755"></a>

## UE::Online::GetExternalAuthTokenTranslationTraits

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 66 · function

```
const FExternalAuthTokenTranslationTraits * UE::Online::GetExternalAuthTokenTranslationTraits(FName SubsystemType,EExternalAuthTokenMethod Method)
```

AST · строки 66–83

```
68 Объявляет — static const TMap<FName, TArray<FExternalAuthTokenTranslationTraits>> SupportedExternalAuthTranslatorTraits = { { TEXT("GDK"), { { ExternalLoginType::XblXstsToken, EExternalAuthTokenMethod::Primary, EExternalAuthTokenTranslationFlags::TokenString } } }, { PS4_SUBSYSTEM, { { ExternalLoginType::PsnIdToken, EExternalAuthTokenMethod::Primary, EExternalAuthTokenTranslationFlags::TokenString } } }, { TEXT("PS5"), { { ExternalLoginType::PsnIdToken, EExternalAuthTokenMethod::Primary, EExternalAuthTokenTranslationFlags::TokenString } } }, { NINTENDO_SUBSYSTEM, { { ExternalLoginType::NintendoNsaIdToken, EExternalAuthTokenMethod::Primary, EExternalAuthTokenTranslationFlags::AuthToken }, { ExternalLoginType::NintendoIdToken, EExternalAuthTokenMethod::Secondary, EExternalAuthTokenTranslationFlags::TokenString } } }, { STEAM_SUBSYSTEM, { { ExternalLoginType::SteamSessionTicket, EExternalAuthTokenMethod::Primary, EExternalAuthTokenTranslationFlags::TokenString } } }, };
77 Если (const TArray<FExternalAuthTokenTranslationTraits>* TraitsArray = SupportedExternalAuthTranslatorTraits.Find(SubsystemType))
79   Возвращает TraitsArray->FindByPredicate([Method](const FExternalAuthTokenTranslationTraits& Value) { return Value.Method == Method; })
82 Возвращает nullptr
```

<a id="sym-548756"></a>

## UE::Online::GetExternalAuthTokenTranslationTraits::__anon2b8fa5ef0202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 79 · function

```
UE::Online::GetExternalAuthTokenTranslationTraits::__anon2b8fa5ef0202(const FExternalAuthTokenTranslationTraits& Value)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [Method]
79 Возвращает Value.Method == Method
```

<a id="sym-548757"></a>

## UE::Online::GetExternalServerAuthTicketTranslationTraits

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 90 · function

```
TDefaultErrorResultInternal<TSharedRef<FExternalServerAuthTicketTranslationTraits>> UE::Online::GetExternalServerAuthTicketTranslationTraits(FName SubsystemType)
```

AST · строки 90–104

```
92 Объявляет — static const TMap<FName, TSharedRef<FExternalServerAuthTicketTranslationTraits>> SupportedExternalServerAuthTicketTranslationTraits = { { TEXT("GDK"), MakeShared<FExternalServerAuthTicketTranslationTraits>(FExternalServerAuthTicketTranslationTraits{ ExternalServerAuthTicketType::XblXstsToken }) }, { PS4_SUBSYSTEM, MakeShared<FExternalServerAuthTicketTranslationTraits>(FExternalServerAuthTicketTranslationTraits{ ExternalServerAuthTicketType::PsnAuthCode }) }, { TEXT("PS5"), MakeShared<FExternalServerAuthTicketTranslationTraits>(FExternalServerAuthTicketTranslationTraits{ ExternalServerAuthTicketType::PsnAuthCode }) }, };
98 Если (const TSharedRef<FExternalServerAuthTicketTranslationTraits>* Traits = SupportedExternalServerAuthTicketTranslationTraits.Find(SubsystemType))
100   Возвращает TDefaultErrorResultInternal<TSharedRef<FExternalServerAuthTicketTranslationTraits>>(*Traits)
103 Возвращает TDefaultErrorResultInternal<TSharedRef<FExternalServerAuthTicketTranslationTraits>>(Errors::NotImplemented())
```

<a id="sym-548758"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Find

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 106 · function

```
TSharedPtr<FAccountInfoOSSAdapter> UE::Online::FAccountInfoRegistryOSSAdapter::Find(FPlatformUserId PlatformUserId) const
```

AST · строки 106–109

```
108 Возвращает StaticCastSharedPtr<FAccountInfoOSSAdapter>(Super::Find(PlatformUserId))
```

<a id="sym-548759"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Find

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 111 · function

```
TSharedPtr<FAccountInfoOSSAdapter> UE::Online::FAccountInfoRegistryOSSAdapter::Find(FAccountId AccountId) const
```

AST · строки 111–114

```
113 Возвращает StaticCastSharedPtr<FAccountInfoOSSAdapter>(Super::Find(AccountId))
```

<a id="sym-548760"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Register

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 116 · function

```
void UE::Online::FAccountInfoRegistryOSSAdapter::Register(const TSharedRef<FAccountInfoOSSAdapter> & AccountInfoNULL)
```

AST · строки 116–120

```
118 Объявляет — FWriteScopeLock Lock(IndexLock);
119 Вызывает DoRegister(AccountInfoNULL)
```

<a id="sym-548761"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Unregister

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 122 · function

```
void UE::Online::FAccountInfoRegistryOSSAdapter::Unregister(FAccountId AccountId)
```

AST · строки 122–133

```
124 Если (TSharedPtr<FAccountInfoOSSAdapter> AccountInfoNULL = Find(AccountId))
126   Объявляет — FWriteScopeLock Lock(IndexLock);
127   Вызывает DoUnregister(AccountInfoNULL.ToSharedRef())
129 Иначе
131   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAccountInfoRegistryOSSAdapter::Unregister] Failed to find account [%ls].", *ToLogString(AccountId))
```

<a id="sym-548762"></a>

## UE::Online::FAuthOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 135 · function

```
void UE::Online::FAuthOSSAdapter::PostInitialize()
```

AST · строки 135–163

```
137 Вызывает Super::PostInitialize()
139 Если (IOnlineIdentityPtr Identity = GetIdentityInterface())
141   Цикл — for (int LocalPlayerNum = 0; LocalPlayerNum < MAX_LOCAL_PLAYERS; ++LocalPlayerNum)
143     Записывает в OnLoginStatusChangedHandle[LocalPlayerNum] значение Identity->OnLoginStatusChangedDelegates[LocalPlayerNum].AddLambda( [WeakThis = TWeakPtr<FAuthOSSAdapter>(StaticCastSharedRef<FAuthOSSAdapter>(AsShared()))](int32 LocalUserNum, ::ELoginStatus::Type OldStatus, ::ELoginStatus::Type NewStatus, const FUniqueNetId& NetId) { if (TSharedPtr<FAuthOSSAdapter> PinnedThis = WeakThis.Pin()) { PinnedThis->HandleLoginStatusChangedImplOp(FAuthHandleLoginStatusChangedImpl::Params{ FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum), static_cast<FOnlineServicesOSSAdapter&>(PinnedThis->Services).GetAccountIdRegistry().FindOrAddHandle(NetId.AsShared()), TranslateLoginStatus(NewStatus) }); } })
154     Если (FUniqueNetIdPtr NetId = Identity->GetUniquePlayerId(LocalPlayerNum))
156       Вызывает HandleLoginStatusChangedImplOp(FAuthHandleLoginStatusChangedImpl::Params{ FPlatformMisc::GetPlatformUserForUserIndex(LocalPlayerNum), static_cast<FOnlineServicesOSSAdapter&>(Services).GetAccountIdRegistry().FindOrAddHandle(NetId.ToSharedRef()), TranslateLoginStatus(Identity->GetLoginStatus(LocalPlayerNum)) })
```

<a id="sym-548763"></a>

## UE::Online::FAuthOSSAdapter::PostInitialize::__anon2b8fa5ef0302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 145 · function

```
UE::Online::FAuthOSSAdapter::PostInitialize::__anon2b8fa5ef0302(int32 LocalUserNum, ::ELoginStatus::Type OldStatus, ::ELoginStatus::Type NewStatus, const FUniqueNetId& NetId)
```

Лямбда AST · строки 145–153

```
144 Захват лямбды — [WeakThis = TWeakPtr<FAuthOSSAdapter>(StaticCastSharedRef<FAuthOSSAdapter>(AsShared()))]
146 Если (TSharedPtr<FAuthOSSAdapter> PinnedThis = WeakThis.Pin())
148   Вызывает PinnedThis->HandleLoginStatusChangedImplOp(FAuthHandleLoginStatusChangedImpl::Params{ FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum), static_cast<FOnlineServicesOSSAdapter&>(PinnedThis->Services).GetAccountIdRegistry().FindOrAddHandle(NetId.AsShared()), TranslateLoginStatus(NewStatus) })
```

<a id="sym-548764"></a>

## UE::Online::FAuthOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 165 · function

```
void UE::Online::FAuthOSSAdapter::PreShutdown()
```

AST · строки 165–176

```
167 Если (IOnlineIdentityPtr Identity = GetIdentityInterface())
169   Цикл — for (int LocalPlayerNum = 0; LocalPlayerNum < MAX_LOCAL_PLAYERS; ++LocalPlayerNum)
171     Вызывает Identity->ClearOnLoginStatusChangedDelegate_Handle(LocalPlayerNum, OnLoginStatusChangedHandle[LocalPlayerNum])
175 Вызывает Super::PreShutdown()
```

<a id="sym-548765"></a>

## UE::Online::FAuthOSSAdapter::Login

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 178 · function

```
TOnlineAsyncOpHandle<FAuthLogin> UE::Online::FAuthOSSAdapter::Login(FAuthLogin::Params && Params)
```

AST · строки 178–311

```
180 Объявляет — TSharedRef<TOnlineAsyncOp<FAuthLogin>> Op = GetOp<FAuthLogin>(MoveTemp(Params));
183 Вызывает Op->Then([this](TOnlineAsyncOp<FAuthLogin>& InAsyncOp) { const FAuthLogin::Params& Params = InAsyncOp.GetParams(); const int32 InitialLocalUserNum = GetIdentityInterface()->GetLocalUserNumFromPlatformUserId(Params.PlatformUserId); if (InitialLocalUserNum == INDEX_NONE) { InAsyncOp.SetError(Errors::InvalidParams()); return; } // Set initial user num on operation. Depending on the implementation the local user num // which completes login may be different from the one which started it. InAsyncOp.Data.Set<int32>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_INITIAL_LOCAL_USER_NUM, InitialLocalUserNum); if (AccountInfoRegistryOSSAdapter.Find(Params.PlatformUserId)) { InAsyncOp.SetError(Errors::Auth::AlreadyLoggedIn()); return; } // Todo: Handle platforms that allow calling login again with a different login type. TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = MakeShared<FAccountInfoOSSAdapter>(); AccountInfoOSSAdapter->LoginStatus = ELoginStatus::NotLoggedIn; // Set user auth data on operation. InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef()); }) // Step 2: Login to OSSv1 identity interface. .Then([this](TOnlineAsyncOp<FAuthLogin>& InAsyncOp) { const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); const int InitialLocalUserNum = GetOpDataChecked<int32>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_INITIAL_LOCAL_USER_NUM); TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, GetIdentityInterface()->OnLoginCompleteDelegates[InitialLocalUserNum], [this, AccountInfoOSSAdapter, WeakOp = InAsyncOp.AsWeak(), Promise = MoveTemp(Promise)](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error) mutable { if (TSharedPtr<TOnlineAsyncOp<FAuthLogin>> Op = WeakOp.Pin()) { if (bWasSuccessful) { // Sanity check UserId if (!UserId.IsValid()) { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failure: Userid was invalid.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); } else { AccountInfoOSSAdapter->AccountId = static_cast<FOnlineServicesOSSAdapter&>(Services).GetAccountIdRegistry().FindOrAddHandle(UserId.AsShared()); AccountInfoOSSAdapter->UniqueNetId = UserId.AsShared(); AccountInfoOSSAdapter->LocalUserNum = LocalUserNum; AccountInfoOSSAdapter->PlatformUserId = GetIdentityInterface()->GetPlatformUserIdFromLocalUserNum(LocalUserNum); } } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failure: Failed to login to OSSv1 identity interface. Error %ls", *GetSubsystem().GetSubsystemName().ToString(), *Error); FOnlineError V2Error = Errors::Unknown(); // TODO: V1 to V2 error conversion/error from string conversion Op->SetError(MoveTemp(V2Error)); } } Promise.EmplaceValue(); }); if (InAsyncOp.GetParams().CredentialsType == LoginCredentialsType::Auto) { GetIdentityInterface()->AutoLogin(InitialLocalUserNum); } else { FOnlineAccountCredentials Credentials; Credentials.Type = InAsyncOp.GetParams().CredentialsType.ToString(); Credentials.Id = InAsyncOp.GetParams().CredentialsId; Credentials.Token = InAsyncOp.GetParams().CredentialsToken.Get<FString>(); // TODO: handle binary token GetIdentityInterface()->Login(InitialLocalUserNum, Credentials); } return Future; }) // Step 4: Fetch dependent data. .Then([this](TOnlineAsyncOp<FAuthLogin>& InAsyncOp) { const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); if (!PopulateAttributes(*AccountInfoOSSAdapter)) { InAsyncOp.SetError(Errors::Unknown()); // Logout. TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, GetIdentityInterface()->OnLogoutCompleteDelegates[AccountInfoOSSAdapter->LocalUserNum], [this, AccountInfoOSSAdapter, Promise = MoveTemp(Promise)](int32 LocalUserNum, bool bWasSuccessful) mutable { if (!bWasSuccessful) { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failed to logout account [%ls].", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId)); } Promise.EmplaceValue(); }); GetIdentityInterface()->Logout(AccountInfoOSSAdapter->LocalUserNum); return Future; } return MakeFulfilledPromise<void>().GetFuture(); }) // Step 6: bookkeeping and notifications. .Then([this](TOnlineAsyncOp<FAuthLogin>& InAsyncOp) { const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); AccountInfoOSSAdapter->LoginStatus = ELoginStatus::LoggedIn; AccountInfoRegistryOSSAdapter.Register(AccountInfoOSSAdapter); UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::Login][%ls] Successfully logged in as [%ls]", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId)); OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfoOSSAdapter, AccountInfoOSSAdapter->LoginStatus }); InAsyncOp.SetResult(FAuthLogin::Result{ AccountInfoOSSAdapter }); }) .Enqueue(GetSerialQueue())
310 Возвращает Op->GetHandle()
```

<a id="sym-548766"></a>

## UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 184 · function

```
UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0402(TOnlineAsyncOp<FAuthLogin>& InAsyncOp)
```

Лямбда AST · строки 184–211

```
183 Захват лямбды — [this]
185 Объявляет — const FAuthLogin::Params& Params = InAsyncOp.GetParams();
187 Объявляет — const int32 InitialLocalUserNum = GetIdentityInterface()->GetLocalUserNumFromPlatformUserId(Params.PlatformUserId);
188 Если (InitialLocalUserNum == INDEX_NONE)
190   Вызывает InAsyncOp.SetError(Errors::InvalidParams())
191   Завершает вызов без значения
196 Вызывает InAsyncOp.Data.Set<int32>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_INITIAL_LOCAL_USER_NUM, InitialLocalUserNum)
198 Если (AccountInfoRegistryOSSAdapter.Find(Params.PlatformUserId))
200   Вызывает InAsyncOp.SetError(Errors::Auth::AlreadyLoggedIn())
201   Завершает вызов без значения
206 Объявляет — TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = MakeShared<FAccountInfoOSSAdapter>();
207 Записывает в AccountInfoOSSAdapter->LoginStatus значение ELoginStatus::NotLoggedIn
210 Вызывает InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef())
```

<a id="sym-548767"></a>

## UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 214 · function

```
UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0502(TOnlineAsyncOp<FAuthLogin>& InAsyncOp)
```

Лямбда AST · строки 214–266

```
213 Захват лямбды — [this]
215 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
216 Объявляет — const int InitialLocalUserNum = GetOpDataChecked<int32>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_INITIAL_LOCAL_USER_NUM);
218 Объявляет — TPromise<void> Promise;
219 Объявляет — TFuture<void> Future = Promise.GetFuture();
220 Вызывает MakeMulticastAdapter(this, GetIdentityInterface()->OnLoginCompleteDelegates[InitialLocalUserNum], [this, AccountInfoOSSAdapter, WeakOp = InAsyncOp.AsWeak(), Promise = MoveTemp(Promise)](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error) mutable { if (TSharedPtr<TOnlineAsyncOp<FAuthLogin>> Op = WeakOp.Pin()) { if (bWasSuccessful) { // Sanity check UserId if (!UserId.IsValid()) { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failure: Userid was invalid.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); } else { AccountInfoOSSAdapter->AccountId = static_cast<FOnlineServicesOSSAdapter&>(Services).GetAccountIdRegistry().FindOrAddHandle(UserId.AsShared()); AccountInfoOSSAdapter->UniqueNetId = UserId.AsShared(); AccountInfoOSSAdapter->LocalUserNum = LocalUserNum; AccountInfoOSSAdapter->PlatformUserId = GetIdentityInterface()->GetPlatformUserIdFromLocalUserNum(LocalUserNum); } } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failure: Failed to login to OSSv1 identity interface. Error %ls", *GetSubsystem().GetSubsystemName().ToString(), *Error); FOnlineError V2Error = Errors::Unknown(); // TODO: V1 to V2 error conversion/error from string conversion Op->SetError(MoveTemp(V2Error)); } } Promise.EmplaceValue(); })
252 Если (InAsyncOp.GetParams().CredentialsType == LoginCredentialsType::Auto)
254   Вызывает GetIdentityInterface()->AutoLogin(InitialLocalUserNum)
256 Иначе
258   Объявляет — FOnlineAccountCredentials Credentials;
259   Записывает в Credentials.Type значение InAsyncOp.GetParams().CredentialsType.ToString()
260   Записывает в Credentials.Id значение InAsyncOp.GetParams().CredentialsId
261   Записывает в Credentials.Token значение InAsyncOp.GetParams().CredentialsToken.Get<FString>()
263   Вызывает GetIdentityInterface()->Login(InitialLocalUserNum, Credentials)
265 Возвращает Future
```

<a id="sym-548768"></a>

## UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0502::__anon2b8fa5ef0602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 222 · function

```
UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0502::__anon2b8fa5ef0602(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error)
```

Лямбда AST · строки 222–250

```
221 Захват лямбды — [this, AccountInfoOSSAdapter, WeakOp = InAsyncOp.AsWeak(), Promise = MoveTemp(Promise)]
223 Если (TSharedPtr<TOnlineAsyncOp<FAuthLogin>> Op = WeakOp.Pin())
225   Если (bWasSuccessful)
228     Если (!UserId.IsValid())
230       Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failure: Userid was invalid.", *GetSubsystem().GetSubsystemName().ToString())
231       Вызывает Op->SetError(Errors::Unknown())
233     Иначе
235       Записывает в AccountInfoOSSAdapter->AccountId значение static_cast<FOnlineServicesOSSAdapter&>(Services).GetAccountIdRegistry().FindOrAddHandle(UserId.AsShared())
236       Записывает в AccountInfoOSSAdapter->UniqueNetId значение UserId.AsShared()
237       Записывает в AccountInfoOSSAdapter->LocalUserNum значение LocalUserNum
238       Записывает в AccountInfoOSSAdapter->PlatformUserId значение GetIdentityInterface()->GetPlatformUserIdFromLocalUserNum(LocalUserNum)
241   Иначе
243     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failure: Failed to login to OSSv1 identity interface. Error %ls", *GetSubsystem().GetSubsystemName().ToString(), *Error)
244     Объявляет — FOnlineError V2Error = Errors::Unknown();
245     Вызывает Op->SetError(MoveTemp(V2Error))
249 Вызывает Promise.EmplaceValue()
```

<a id="sym-548769"></a>

## UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 269 · function

```
UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0702(TOnlineAsyncOp<FAuthLogin>& InAsyncOp)
```

Лямбда AST · строки 269–294

```
268 Захват лямбды — [this]
270 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
272 Если (!PopulateAttributes(*AccountInfoOSSAdapter))
274   Вызывает InAsyncOp.SetError(Errors::Unknown())
277   Объявляет — TPromise<void> Promise;
278   Объявляет — TFuture<void> Future = Promise.GetFuture();
279   Вызывает MakeMulticastAdapter(this, GetIdentityInterface()->OnLogoutCompleteDelegates[AccountInfoOSSAdapter->LocalUserNum], [this, AccountInfoOSSAdapter, Promise = MoveTemp(Promise)](int32 LocalUserNum, bool bWasSuccessful) mutable { if (!bWasSuccessful) { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failed to logout account [%ls].", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId)); } Promise.EmplaceValue(); })
289   Вызывает GetIdentityInterface()->Logout(AccountInfoOSSAdapter->LocalUserNum)
290   Возвращает Future
293 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-548770"></a>

## UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0702::__anon2b8fa5ef0802

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 281 · function

```
UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0702::__anon2b8fa5ef0802(int32 LocalUserNum, bool bWasSuccessful)
```

Лямбда AST · строки 281–287

```
280 Захват лямбды — [this, AccountInfoOSSAdapter, Promise = MoveTemp(Promise)]
282 Если (!bWasSuccessful)
284   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failed to logout account [%ls].", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId))
286 Вызывает Promise.EmplaceValue()
```

<a id="sym-548771"></a>

## UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0902

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 297 · function

```
UE::Online::FAuthOSSAdapter::Login::__anon2b8fa5ef0902(TOnlineAsyncOp<FAuthLogin>& InAsyncOp)
```

Лямбда AST · строки 297–307

```
296 Захват лямбды — [this]
298 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
300 Записывает в AccountInfoOSSAdapter->LoginStatus значение ELoginStatus::LoggedIn
301 Вызывает AccountInfoRegistryOSSAdapter.Register(AccountInfoOSSAdapter)
303 Вызывает UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::Login][%ls] Successfully logged in as [%ls]", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId))
304 Вызывает OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfoOSSAdapter, AccountInfoOSSAdapter->LoginStatus })
306 Вызывает InAsyncOp.SetResult(FAuthLogin::Result{ AccountInfoOSSAdapter })
```

<a id="sym-548772"></a>

## UE::Online::FAuthOSSAdapter::Logout

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 313 · function

```
TOnlineAsyncOpHandle<FAuthLogout> UE::Online::FAuthOSSAdapter::Logout(FAuthLogout::Params && Params)
```

AST · строки 313–366

```
315 Объявляет — TSharedRef<TOnlineAsyncOp<FAuthLogout>> Op = GetOp<FAuthLogout>(MoveTemp(Params));
318 Вызывает Op->Then([this](TOnlineAsyncOp<FAuthLogout>& InAsyncOp) { const FAuthLogout::Params& Params = InAsyncOp.GetParams(); TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.LocalAccountId); if (!AccountInfoOSSAdapter) { InAsyncOp.SetError(Errors::InvalidUser()); return; } // Set user auth data on operation. InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef()); }) // Step 2: Logout the user. .Then([this](TOnlineAsyncOp<FAuthLogout>& InAsyncOp) { const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, GetIdentityInterface()->OnLogoutCompleteDelegates[AccountInfoOSSAdapter->LocalUserNum], [this, AccountInfoOSSAdapter, Promise = MoveTemp(Promise)](int32 LocalUserNum, bool bWasSuccessful) mutable { if (!bWasSuccessful) { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Logout][%ls] Failed to logout account [%ls].", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId)); } Promise.EmplaceValue(); }); GetIdentityInterface()->Logout(AccountInfoOSSAdapter->LocalUserNum); return Future; }) // Step 3: bookkeeping and notifications. .Then([this](TOnlineAsyncOp<FAuthLogout>& InAsyncOp) { const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::Logout][%ls] Successfully logged out [%ls]", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId)); AccountInfoOSSAdapter->LoginStatus = ELoginStatus::NotLoggedIn; OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfoOSSAdapter, AccountInfoOSSAdapter->LoginStatus }); AccountInfoRegistryOSSAdapter.Unregister(AccountInfoOSSAdapter->AccountId); InAsyncOp.SetResult(FAuthLogout::Result{}); }) .Enqueue(GetSerialQueue())
365 Возвращает Op->GetHandle()
```

<a id="sym-548773"></a>

## UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0a02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 319 · function

```
UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0a02(TOnlineAsyncOp<FAuthLogout>& InAsyncOp)
```

Лямбда AST · строки 319–331

```
318 Захват лямбды — [this]
320 Объявляет — const FAuthLogout::Params& Params = InAsyncOp.GetParams();
322 Объявляет — TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.LocalAccountId);
323 Если (!AccountInfoOSSAdapter)
325   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
326   Завершает вызов без значения
330 Вызывает InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef())
```

<a id="sym-548774"></a>

## UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0b02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 334 · function

```
UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0b02(TOnlineAsyncOp<FAuthLogout>& InAsyncOp)
```

Лямбда AST · строки 334–351

```
333 Захват лямбды — [this]
335 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
337 Объявляет — TPromise<void> Promise;
338 Объявляет — TFuture<void> Future = Promise.GetFuture();
339 Вызывает MakeMulticastAdapter(this, GetIdentityInterface()->OnLogoutCompleteDelegates[AccountInfoOSSAdapter->LocalUserNum], [this, AccountInfoOSSAdapter, Promise = MoveTemp(Promise)](int32 LocalUserNum, bool bWasSuccessful) mutable { if (!bWasSuccessful) { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Logout][%ls] Failed to logout account [%ls].", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId)); } Promise.EmplaceValue(); })
349 Вызывает GetIdentityInterface()->Logout(AccountInfoOSSAdapter->LocalUserNum)
350 Возвращает Future
```

<a id="sym-548775"></a>

## UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0b02::__anon2b8fa5ef0c02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 341 · function

```
UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0b02::__anon2b8fa5ef0c02(int32 LocalUserNum, bool bWasSuccessful)
```

Лямбда AST · строки 341–347

```
340 Захват лямбды — [this, AccountInfoOSSAdapter, Promise = MoveTemp(Promise)]
342 Если (!bWasSuccessful)
344   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Logout][%ls] Failed to logout account [%ls].", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId))
346 Вызывает Promise.EmplaceValue()
```

<a id="sym-548776"></a>

## UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0d02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 354 · function

```
UE::Online::FAuthOSSAdapter::Logout::__anon2b8fa5ef0d02(TOnlineAsyncOp<FAuthLogout>& InAsyncOp)
```

Лямбда AST · строки 354–362

```
353 Захват лямбды — [this]
355 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
357 Вызывает UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::Logout][%ls] Successfully logged out [%ls]", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId))
358 Записывает в AccountInfoOSSAdapter->LoginStatus значение ELoginStatus::NotLoggedIn
359 Вызывает OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfoOSSAdapter, AccountInfoOSSAdapter->LoginStatus })
360 Вызывает AccountInfoRegistryOSSAdapter.Unregister(AccountInfoOSSAdapter->AccountId)
361 Вызывает InAsyncOp.SetResult(FAuthLogout::Result{})
```

<a id="sym-548777"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 368 · function

```
TOnlineAsyncOpHandle<FAuthQueryExternalServerAuthTicket> UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket(FAuthQueryExternalServerAuthTicket::Params && Params)
```

AST · строки 368–410

```
370 Объявляет — TOnlineAsyncOpRef<FAuthQueryExternalServerAuthTicket> Op = GetOp<FAuthQueryExternalServerAuthTicket>(MoveTemp(Params));
373 Вызывает Op->Then([this](TOnlineAsyncOp<FAuthQueryExternalServerAuthTicket>& InAsyncOp) { const FAuthQueryExternalServerAuthTicket::Params& Params = InAsyncOp.GetParams(); // Check for supported translator TDefaultErrorResultInternal<TSharedRef<FExternalServerAuthTicketTranslationTraits>> TranslationTraits = GetExternalServerAuthTicketTranslationTraits(GetSubsystem().GetSubsystemName()); if (!TranslationTraits.IsOk()) { InAsyncOp.SetError(MoveTemp(TranslationTraits.GetErrorValue())); return; } // Set translator traits on operation. InAsyncOp.Data.Set<TSharedRef<FExternalServerAuthTicketTranslationTraits>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_SERVER_AUTH_TICKET_TRANSLATION_TRAITS, TranslationTraits.GetOkValue()); // Look up logged in user. TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.LocalAccountId); if (!AccountInfoOSSAdapter) { InAsyncOp.SetError(Errors::InvalidUser()); return; } // Set user auth data on operation. InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef()); }) // Step 2: Fetch OSSv1 auth ticket data and signal result. .Then([this](TOnlineAsyncOp<FAuthQueryExternalServerAuthTicket>& InAsyncOp) { const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); const TSharedRef<FExternalServerAuthTicketTranslationTraits>& ExternalServerAuthTicketTranslationTraits = GetOpDataChecked<TSharedRef<FExternalServerAuthTicketTranslationTraits>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS); InAsyncOp.SetResult(FAuthQueryExternalServerAuthTicket::Result{FExternalServerAuthTicket{ExternalServerAuthTicketTranslationTraits->ExternalTicketType, GetIdentityInterface()->GetAuthToken(AccountInfoOSSAdapter->LocalUserNum)}}); }) .Enqueue(GetSerialQueue())
409 Возвращает Op->GetHandle()
```

<a id="sym-548778"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket::__anon2b8fa5ef0e02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 374 · function

```
UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket::__anon2b8fa5ef0e02(TOnlineAsyncOp<FAuthQueryExternalServerAuthTicket>& InAsyncOp)
```

Лямбда AST · строки 374–398

```
373 Захват лямбды — [this]
375 Объявляет — const FAuthQueryExternalServerAuthTicket::Params& Params = InAsyncOp.GetParams();
378 Объявляет — TDefaultErrorResultInternal<TSharedRef<FExternalServerAuthTicketTranslationTraits>> TranslationTraits = GetExternalServerAuthTicketTranslationTraits(GetSubsystem().GetSubsystemName());
379 Если (!TranslationTraits.IsOk())
381   Вызывает InAsyncOp.SetError(MoveTemp(TranslationTraits.GetErrorValue()))
382   Завершает вызов без значения
386 Вызывает InAsyncOp.Data.Set<TSharedRef<FExternalServerAuthTicketTranslationTraits>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_SERVER_AUTH_TICKET_TRANSLATION_TRAITS, TranslationTraits.GetOkValue())
389 Объявляет — TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.LocalAccountId);
390 Если (!AccountInfoOSSAdapter)
392   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
393   Завершает вызов без значения
397 Вызывает InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef())
```

<a id="sym-548779"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket::__anon2b8fa5ef0f02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 401 · function

```
UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket::__anon2b8fa5ef0f02(TOnlineAsyncOp<FAuthQueryExternalServerAuthTicket>& InAsyncOp)
```

Лямбда AST · строки 401–406

```
400 Захват лямбды — [this]
402 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
403 Объявляет — const TSharedRef<FExternalServerAuthTicketTranslationTraits>& ExternalServerAuthTicketTranslationTraits = GetOpDataChecked<TSharedRef<FExternalServerAuthTicketTranslationTraits>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS);
405 Вызывает InAsyncOp.SetResult(FAuthQueryExternalServerAuthTicket::Result{FExternalServerAuthTicket{ExternalServerAuthTicketTranslationTraits->ExternalTicketType, GetIdentityInterface()->GetAuthToken(AccountInfoOSSAdapter->LocalUserNum)}})
```

<a id="sym-548780"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalAuthToken

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 412 · function

```
TOnlineAsyncOpHandle<FAuthQueryExternalAuthToken> UE::Online::FAuthOSSAdapter::QueryExternalAuthToken(FAuthQueryExternalAuthToken::Params && Params)
```

AST · строки 412–530

```
414 Объявляет — TOnlineAsyncOpRef<FAuthQueryExternalAuthToken> Op = GetOp<FAuthQueryExternalAuthToken>(MoveTemp(Params));
417 Вызывает Op->Then([this](TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp) { const FAuthQueryExternalAuthToken::Params& Params = InAsyncOp.GetParams(); // Check for supported translator const FExternalAuthTokenTranslationTraits* TranslationTraits = GetExternalAuthTokenTranslationTraits(GetSubsystem().GetSubsystemName(), Params.Method); if (TranslationTraits == nullptr) { InAsyncOp.SetError(Errors::NotImplemented()); return; } // Set translator traits on operation. InAsyncOp.Data.Set<const FExternalAuthTokenTranslationTraits*>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS, TranslationTraits); // Look up logged in user. TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.LocalAccountId); if (!AccountInfoOSSAdapter) { InAsyncOp.SetError(Errors::InvalidUser()); return; } // Set user auth data on operation. InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef()); }) // Step 2: Fetch OSSv1 token data. .Then([this](TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp) { const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); const FExternalAuthTokenTranslationTraits* ExternalAuthTokenTranslationTraits = GetOpDataChecked<const FExternalAuthTokenTranslationTraits*>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS); TPromise<FString> Promise; TFuture<FString> Future = Promise.GetFuture(); if (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::AuthToken)) { Promise.EmplaceValue(GetIdentityInterface()->GetAuthToken(AccountInfoOSSAdapter->LocalUserNum)); } else if (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenString | EExternalAuthTokenTranslationFlags::TokenBinary)) { GetIdentityInterface()->GetLinkedAccountAuthToken(AccountInfoOSSAdapter->LocalUserNum, FString(), *MakeDelegateAdapter(this, [this, WeakOp = InAsyncOp.AsWeak(), Promise = MoveTemp(Promise), ExternalAuthTokenTranslationTraits](int32 LocalUserNum, bool bWasSuccessful, const ::FExternalAuthToken& AuthToken) mutable { if (TSharedPtr<TOnlineAsyncOp<FAuthQueryExternalAuthToken>> Op = WeakOp.Pin()) { if (bWasSuccessful) { if (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenString)) { if (AuthToken.HasTokenString()) { Promise.EmplaceValue(AuthToken.TokenString); } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] Failed: Token string not found.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else if (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenBinary)) { if (AuthToken.HasTokenData()) { // Convert binary to hex representation. Promise.EmplaceValue(FString::FromHexBlob(AuthToken.TokenData.GetData(), AuthToken.TokenData.Num())); } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] Failed: Token binary data not found.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else { checkNoEntry(); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] GetLinkedAccountAuthToken failed.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else { Promise.EmplaceValue(); } })); } else { // Getting here means the traits were setup incorrectly. InAsyncOp.SetError(Errors::Unknown()); Promise.EmplaceValue(); } return Future; }) // Step 3: Signal valid result. .Then([this](TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp, FString&& ResolvedExternalAuthToken) { const FExternalAuthTokenTranslationTraits* ExternalAuthTokenTranslationTraits = GetOpDataChecked<const FExternalAuthTokenTranslationTraits*>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS); InAsyncOp.SetResult(FAuthQueryExternalAuthToken::Result{FExternalAuthToken{ExternalAuthTokenTranslationTraits->ExternalLoginType, MoveTemp(ResolvedExternalAuthToken)}}); }) .Enqueue(GetSerialQueue())
529 Возвращает Op->GetHandle()
```

<a id="sym-548781"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1002

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 418 · function

```
UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1002(TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp)
```

Лямбда AST · строки 418–442

```
417 Захват лямбды — [this]
419 Объявляет — const FAuthQueryExternalAuthToken::Params& Params = InAsyncOp.GetParams();
422 Объявляет — const FExternalAuthTokenTranslationTraits* TranslationTraits = GetExternalAuthTokenTranslationTraits(GetSubsystem().GetSubsystemName(), Params.Method);
423 Если (TranslationTraits == nullptr)
425   Вызывает InAsyncOp.SetError(Errors::NotImplemented())
426   Завершает вызов без значения
430 Вызывает InAsyncOp.Data.Set<const FExternalAuthTokenTranslationTraits*>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS, TranslationTraits)
433 Объявляет — TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.LocalAccountId);
434 Если (!AccountInfoOSSAdapter)
436   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
437   Завершает вызов без значения
441 Вызывает InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef())
```

<a id="sym-548782"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 445 · function

```
UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1102(TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp)
```

Лямбда AST · строки 445–520

```
444 Захват лямбды — [this]
446 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
447 Объявляет — const FExternalAuthTokenTranslationTraits* ExternalAuthTokenTranslationTraits = GetOpDataChecked<const FExternalAuthTokenTranslationTraits*>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS);
449 Объявляет — TPromise<FString> Promise;
450 Объявляет — TFuture<FString> Future = Promise.GetFuture();
452 Если (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::AuthToken))
454   Вызывает Promise.EmplaceValue(GetIdentityInterface()->GetAuthToken(AccountInfoOSSAdapter->LocalUserNum))
456 Иначе
456   Если (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenString | EExternalAuthTokenTranslationFlags::TokenBinary))
458     Вызывает GetIdentityInterface()->GetLinkedAccountAuthToken(AccountInfoOSSAdapter->LocalUserNum, FString(), *MakeDelegateAdapter(this, [this, WeakOp = InAsyncOp.AsWeak(), Promise = MoveTemp(Promise), ExternalAuthTokenTranslationTraits](int32 LocalUserNum, bool bWasSuccessful, const ::FExternalAuthToken& AuthToken) mutable { if (TSharedPtr<TOnlineAsyncOp<FAuthQueryExternalAuthToken>> Op = WeakOp.Pin()) { if (bWasSuccessful) { if (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenString)) { if (AuthToken.HasTokenString()) { Promise.EmplaceValue(AuthToken.TokenString); } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] Failed: Token string not found.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else if (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenBinary)) { if (AuthToken.HasTokenData()) { // Convert binary to hex representation. Promise.EmplaceValue(FString::FromHexBlob(AuthToken.TokenData.GetData(), AuthToken.TokenData.Num())); } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] Failed: Token binary data not found.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else { checkNoEntry(); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else { UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] GetLinkedAccountAuthToken failed.", *GetSubsystem().GetSubsystemName().ToString()); Op->SetError(Errors::Unknown()); Promise.EmplaceValue(); } } else { Promise.EmplaceValue(); } }))
512   Иначе
515     Вызывает InAsyncOp.SetError(Errors::Unknown())
516     Вызывает Promise.EmplaceValue()
519 Возвращает Future
```

<a id="sym-548783"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1102::__anon2b8fa5ef1202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 460 · function

```
UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1102::__anon2b8fa5ef1202(int32 LocalUserNum, bool bWasSuccessful, const ::FExternalAuthToken& AuthToken)
```

Лямбда AST · строки 460–510

```
459 Захват лямбды — [this, WeakOp = InAsyncOp.AsWeak(), Promise = MoveTemp(Promise), ExternalAuthTokenTranslationTraits]
461 Если (TSharedPtr<TOnlineAsyncOp<FAuthQueryExternalAuthToken>> Op = WeakOp.Pin())
463   Если (bWasSuccessful)
465     Если (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenString))
467       Если (AuthToken.HasTokenString())
469         Вызывает Promise.EmplaceValue(AuthToken.TokenString)
471       Иначе
473         Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] Failed: Token string not found.", *GetSubsystem().GetSubsystemName().ToString())
474         Вызывает Op->SetError(Errors::Unknown())
475         Вызывает Promise.EmplaceValue()
478     Иначе
478       Если (EnumHasAnyFlags(ExternalAuthTokenTranslationTraits->Flags, EExternalAuthTokenTranslationFlags::TokenBinary))
480         Если (AuthToken.HasTokenData())
483           Вызывает Promise.EmplaceValue(FString::FromHexBlob(AuthToken.TokenData.GetData(), AuthToken.TokenData.Num()))
485         Иначе
487           Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] Failed: Token binary data not found.", *GetSubsystem().GetSubsystemName().ToString())
488           Вызывает Op->SetError(Errors::Unknown())
489           Вызывает Promise.EmplaceValue()
492       Иначе
494         Вызывает checkNoEntry()
495         Вызывает Op->SetError(Errors::Unknown())
496         Вызывает Promise.EmplaceValue()
499   Иначе
501     Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::QueryExternalAuthToken][%ls] GetLinkedAccountAuthToken failed.", *GetSubsystem().GetSubsystemName().ToString())
502     Вызывает Op->SetError(Errors::Unknown())
503     Вызывает Promise.EmplaceValue()
506 Иначе
508   Вызывает Promise.EmplaceValue()
```

<a id="sym-548784"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 523 · function

```
UE::Online::FAuthOSSAdapter::QueryExternalAuthToken::__anon2b8fa5ef1302(TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp, FString&& ResolvedExternalAuthToken)
```

Лямбда AST · строки 523–526

```
522 Захват лямбды — [this]
524 Объявляет — const FExternalAuthTokenTranslationTraits* ExternalAuthTokenTranslationTraits = GetOpDataChecked<const FExternalAuthTokenTranslationTraits*>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_EXTERNAL_AUTH_TOKEN_TRANSLATION_TRAITS);
525 Вызывает InAsyncOp.SetResult(FAuthQueryExternalAuthToken::Result{FExternalAuthToken{ExternalAuthTokenTranslationTraits->ExternalLoginType, MoveTemp(ResolvedExternalAuthToken)}})
```

<a id="sym-548785"></a>

## UE::Online::FAuthOSSAdapter::GetUniqueNetId

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 532 · function

```
FUniqueNetIdPtr UE::Online::FAuthOSSAdapter::GetUniqueNetId(FAccountId AccountId) const
```

AST · строки 532–537

```
534 Вызывает check(!AccountId.IsValid() || AccountId.GetOnlineServicesType() == GetOnlineServicesOSSAdapter().GetServicesProvider())
536 Возвращает GetOnlineServicesOSSAdapter().GetAccountIdRegistry().GetIdValue(AccountId)
```

<a id="sym-548786"></a>

## UE::Online::FAuthOSSAdapter::GetAccountId

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 539 · function

```
FAccountId UE::Online::FAuthOSSAdapter::GetAccountId(const FUniqueNetIdRef & UniqueNetId) const
```

AST · строки 539–544

```
541 Вызывает check(UniqueNetId->GetType() == GetSubsystem().GetSubsystemName())
543 Возвращает GetOnlineServicesOSSAdapter().GetAccountIdRegistry().FindOrAddHandle(UniqueNetId)
```

<a id="sym-548787"></a>

## UE::Online::FAuthOSSAdapter::GetLocalUserNum

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 546 · function

```
int32 UE::Online::FAuthOSSAdapter::GetLocalUserNum(FAccountId AccountId) const
```

AST · строки 546–550

```
548 Объявляет — TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(AccountId);
549 Возвращает AccountInfoOSSAdapter ? AccountInfoOSSAdapter->LocalUserNum : INDEX_NONE
```

<a id="sym-548788"></a>

## UE::Online::FAuthOSSAdapter::CheckMetadata

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 553 · function

```
void UE::Online::FAuthOSSAdapter::CheckMetadata()
```

AST · строки 553–560

```
556 Вызывает ToLogString(FAuthHandleLoginStatusChangedImpl::Params())
557 Вызывает ToLogString(FAuthHandleLoginStatusChangedImpl::Result())
558 Вызывает Meta::VisitFields(FAuthHandleLoginStatusChangedImpl::Params(), [](const TCHAR* Name, auto& Field) { return false; })
559 Вызывает Meta::VisitFields(FAuthHandleLoginStatusChangedImpl::Result(), [](const TCHAR* Name, auto& Field) { return false; })
```

<a id="sym-548789"></a>

## UE::Online::FAuthOSSAdapter::CheckMetadata::__anon2b8fa5ef1402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 558 · function

```
UE::Online::FAuthOSSAdapter::CheckMetadata::__anon2b8fa5ef1402(const TCHAR* Name, auto& Field)
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — []
558 Возвращает false
```

<a id="sym-548790"></a>

## UE::Online::FAuthOSSAdapter::CheckMetadata::__anon2b8fa5ef1502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 559 · function

```
UE::Online::FAuthOSSAdapter::CheckMetadata::__anon2b8fa5ef1502(const TCHAR* Name, auto& Field)
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — []
559 Возвращает false
```

<a id="sym-548791"></a>

## UE::Online::FAuthOSSAdapter::GetAccountInfoRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 563 · function

```
const FAccountInfoRegistry & UE::Online::FAuthOSSAdapter::GetAccountInfoRegistry() const
```

Границы Ctags · строки 563–566

```
565 Возвращает AccountInfoRegistryOSSAdapter
```

<a id="sym-548792"></a>

## UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 568 · function

```
const FOnlineServicesOSSAdapter & UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter() const
```

Границы Ctags · строки 568–571

```
570 Возвращает const_cast<FAuthOSSAdapter*>(this)->GetOnlineServicesOSSAdapter()
```

<a id="sym-548793"></a>

## UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 573 · function

```
FOnlineServicesOSSAdapter & UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter()
```

Границы Ctags · строки 573–576

```
575 Возвращает static_cast<FOnlineServicesOSSAdapter&>(Services)
```

<a id="sym-548794"></a>

## UE::Online::FAuthOSSAdapter::GetSubsystem

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 578 · function

```
const IOnlineSubsystem & UE::Online::FAuthOSSAdapter::GetSubsystem() const
```

Границы Ctags · строки 578–581

```
580 Возвращает GetOnlineServicesOSSAdapter().GetSubsystem()
```

<a id="sym-548795"></a>

## UE::Online::FAuthOSSAdapter::GetIdentityInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 583 · function

```
IOnlineIdentityPtr UE::Online::FAuthOSSAdapter::GetIdentityInterface() const
```

AST · строки 583–586

```
585 Возвращает GetSubsystem().GetIdentityInterface()
```

<a id="sym-548796"></a>

## UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 588 · function

```
TOnlineAsyncOpHandle<FAuthHandleLoginStatusChangedImpl> UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp(FAuthHandleLoginStatusChangedImpl::Params && Params)
```

AST · строки 588–651

```
590 Объявляет — TOnlineAsyncOpRef<FAuthHandleLoginStatusChangedImpl> Op = GetOp<FAuthHandleLoginStatusChangedImpl>(MoveTemp(Params));
593 Вызывает Op->Then([this](TOnlineAsyncOp<FAuthHandleLoginStatusChangedImpl>& InAsyncOp) { const FAuthHandleLoginStatusChangedImpl::Params& Params = InAsyncOp.GetParams(); TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.AccountId); if (!AccountInfoOSSAdapter) { if (CVarAuthRegisterAccountLoggedInThroughOSSEnabled.GetValueOnAnyThread()) { // In case of Login get called without going through the OSSv2 OSS Adapter, add logged in user to AccountInfoRegistry as well AccountInfoOSSAdapter = MakeShared<FAccountInfoOSSAdapter>(); AccountInfoOSSAdapter->AccountId = Params.AccountId; AccountInfoOSSAdapter->PlatformUserId = Params.PlatformUserId; AccountInfoOSSAdapter->LoginStatus = ELoginStatus::NotLoggedIn; AccountInfoOSSAdapter->LocalUserNum = FPlatformMisc::GetUserIndexForPlatformUser(Params.PlatformUserId); AccountInfoOSSAdapter->UniqueNetId = GetIdentityInterface()->GetUniquePlayerId(AccountInfoOSSAdapter->LocalUserNum); if (!PopulateAttributes(*AccountInfoOSSAdapter)) { InAsyncOp.SetError(Errors::InvalidUser()); return; } AccountInfoRegistryOSSAdapter.Register(AccountInfoOSSAdapter.ToSharedRef()); } else { InAsyncOp.SetError(Errors::InvalidUser()); return; } } // Don't send duplicate notification during login if (AccountInfoOSSAdapter->LoginStatus == Params.NewLoginStatus) { UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::HandleLoginStatusChangedImplOp][%ls] Login status has not changed. Ignoring event. [%ls] Current Status: %ls", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId), *ToLogString(Params.NewLoginStatus)); InAsyncOp.SetResult(FAuthHandleLoginStatusChangedImpl::Result{}); return; } // Set user auth data on operation. InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef()); }) // Step 2: Update status and notify. .Then([this](TOnlineAsyncOp<FAuthHandleLoginStatusChangedImpl>& InAsyncOp) { const FAuthHandleLoginStatusChangedImpl::Params& Params = InAsyncOp.GetParams(); const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO); UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::HandleLoginStatusChangedImplOp][%ls] Login status changed for account [%ls]: %ls => %ls.", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId), *ToLogString(AccountInfoOSSAdapter->LoginStatus), *ToLogString(Params.NewLoginStatus)); AccountInfoOSSAdapter->LoginStatus = Params.NewLoginStatus; OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfoOSSAdapter, AccountInfoOSSAdapter->LoginStatus }); InAsyncOp.SetResult(FAuthHandleLoginStatusChangedImpl::Result{}); }) .Enqueue(GetSerialQueue())
650 Возвращает Op->GetHandle()
```

<a id="sym-548797"></a>

## UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp::__anon2b8fa5ef1602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 594 · function

```
UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp::__anon2b8fa5ef1602(TOnlineAsyncOp<FAuthHandleLoginStatusChangedImpl>& InAsyncOp)
```

Лямбда AST · строки 594–635

```
593 Захват лямбды — [this]
595 Объявляет — const FAuthHandleLoginStatusChangedImpl::Params& Params = InAsyncOp.GetParams();
597 Объявляет — TSharedPtr<FAccountInfoOSSAdapter> AccountInfoOSSAdapter = AccountInfoRegistryOSSAdapter.Find(Params.AccountId);
599 Если (!AccountInfoOSSAdapter)
601   Если (CVarAuthRegisterAccountLoggedInThroughOSSEnabled.GetValueOnAnyThread())
604     Записывает в AccountInfoOSSAdapter значение MakeShared<FAccountInfoOSSAdapter>()
605     Записывает в AccountInfoOSSAdapter->AccountId значение Params.AccountId
606     Записывает в AccountInfoOSSAdapter->PlatformUserId значение Params.PlatformUserId
607     Записывает в AccountInfoOSSAdapter->LoginStatus значение ELoginStatus::NotLoggedIn
608     Записывает в AccountInfoOSSAdapter->LocalUserNum значение FPlatformMisc::GetUserIndexForPlatformUser(Params.PlatformUserId)
609     Записывает в AccountInfoOSSAdapter->UniqueNetId значение GetIdentityInterface()->GetUniquePlayerId(AccountInfoOSSAdapter->LocalUserNum)
610     Если (!PopulateAttributes(*AccountInfoOSSAdapter))
612       Вызывает InAsyncOp.SetError(Errors::InvalidUser())
613       Завершает вызов без значения
615     Вызывает AccountInfoRegistryOSSAdapter.Register(AccountInfoOSSAdapter.ToSharedRef())
617   Иначе
619     Вызывает InAsyncOp.SetError(Errors::InvalidUser())
620     Завершает вызов без значения
625 Если (AccountInfoOSSAdapter->LoginStatus == Params.NewLoginStatus)
627   Вызывает UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::HandleLoginStatusChangedImplOp][%ls] Login status has not changed. Ignoring event. [%ls] Current Status: %ls", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId), *ToLogString(Params.NewLoginStatus))
629   Вызывает InAsyncOp.SetResult(FAuthHandleLoginStatusChangedImpl::Result{})
630   Завершает вызов без значения
634 Вызывает InAsyncOp.Data.Set<TSharedRef<FAccountInfoOSSAdapter>>(UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO, AccountInfoOSSAdapter.ToSharedRef())
```

<a id="sym-548798"></a>

## UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp::__anon2b8fa5ef1702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 638 · function

```
UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp::__anon2b8fa5ef1702(TOnlineAsyncOp<FAuthHandleLoginStatusChangedImpl>& InAsyncOp)
```

Лямбда AST · строки 638–647

```
637 Захват лямбды — [this]
639 Объявляет — const FAuthHandleLoginStatusChangedImpl::Params& Params = InAsyncOp.GetParams();
640 Объявляет — const TSharedRef<FAccountInfoOSSAdapter>& AccountInfoOSSAdapter = GetOpDataChecked<TSharedRef<FAccountInfoOSSAdapter>>(InAsyncOp, UE_ONLINE_AUTH_OSS_ADAPTER_KEY_NAME_ACCOUNT_INFO);
642 Вызывает UE_LOGF(LogOnlineServices, Log, "[FAuthOSSAdapter::HandleLoginStatusChangedImplOp][%ls] Login status changed for account [%ls]: %ls => %ls.", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter->AccountId), *ToLogString(AccountInfoOSSAdapter->LoginStatus), *ToLogString(Params.NewLoginStatus))
644 Записывает в AccountInfoOSSAdapter->LoginStatus значение Params.NewLoginStatus
645 Вызывает OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfoOSSAdapter, AccountInfoOSSAdapter->LoginStatus })
646 Вызывает InAsyncOp.SetResult(FAuthHandleLoginStatusChangedImpl::Result{})
```

<a id="sym-548799"></a>

## UE::Online::FAuthOSSAdapter::PopulateAttributes

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/AuthOSSAdapter.cpp, строка 653 · function

```
bool UE::Online::FAuthOSSAdapter::PopulateAttributes(FAccountInfoOSSAdapter & AccountInfoOSSAdapter) const
```

AST · строки 653–676

```
655 Если (AccountInfoOSSAdapter.UniqueNetId && AccountInfoOSSAdapter.UniqueNetId->IsValid())
657   Объявляет — TSharedPtr<FUserOnlineAccount> UserOnlineAccount = GetIdentityInterface()->GetUserAccount(*AccountInfoOSSAdapter.UniqueNetId);
658   Если (UserOnlineAccount)
660     Вызывает AccountInfoOSSAdapter.Attributes.Emplace(AccountAttributeData::DisplayName, UserOnlineAccount->GetDisplayName())
661     Возвращает true
664   Объявляет — FString Displayname = GetIdentityInterface()->GetPlayerNickname(*AccountInfoOSSAdapter.UniqueNetId);
666   Если (!Displayname.IsEmpty())
668     Вызывает AccountInfoOSSAdapter.Attributes.Emplace(AccountAttributeData::DisplayName, GetIdentityInterface()->GetPlayerNickname(*AccountInfoOSSAdapter.UniqueNetId))
669     Возвращает true
673 Вызывает UE_LOGF(LogOnlineServices, Warning, "[FAuthOSSAdapter::Login][%ls] Failure: Failed to find UserOnlineAccount for account %ls", *GetSubsystem().GetSubsystemName().ToString(), *ToLogString(AccountInfoOSSAdapter.AccountId))
675 Возвращает false
```

<a id="sym-548800"></a>

## UE::Online::OfferV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 8 · function

```
FOffer UE::Online::OfferV1toV2(FOnlineStoreOfferRef OfferV1)
```

AST · строки 8–30

```
10 Объявляет — FOffer RetOffer;
12 Записывает в RetOffer.OfferId значение OfferV1->OfferId
13 Записывает в RetOffer.Title значение OfferV1->Title
14 Записывает в RetOffer.Description значение OfferV1->Description
15 Записывает в RetOffer.LongDescription значение OfferV1->LongDescription
16 Записывает в RetOffer.CurrencyCode значение OfferV1->CurrencyCode
17 Записывает в RetOffer.FormattedRegularPrice значение OfferV1->RegularPriceText
18 Записывает в RetOffer.RegularPrice значение OfferV1->RegularPrice
19 Записывает в RetOffer.FormattedPrice значение OfferV1->PriceText
20 Записывает в RetOffer.Price значение OfferV1->NumericPrice
21 Записывает в RetOffer.ReleaseDate значение OfferV1->ReleaseDate
22 Записывает в RetOffer.ExpirationDate значение OfferV1->ExpirationDate
23 Записывает в RetOffer.AdditionalData значение OfferV1->DynamicFields
26 Записывает в RetOffer.PurchaseLimit значение -1
27 Записывает в RetOffer.PriceDecimalPoint значение 2
29 Возвращает RetOffer
```

<a id="sym-548801"></a>

## UE::Online::EntitlementV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 32 · function

```
TArray<FEntitlement> UE::Online::EntitlementV1toV2(const FPurchaseReceipt & Receipt)
```

AST · строки 32–54

```
34 Объявляет — TArray<FEntitlement> Entitlements;
36 Если (Receipt.TransactionState == EPurchaseTransactionState::Purchased || Receipt.TransactionState == EPurchaseTransactionState::Restored)
38   Перебор — for (const FPurchaseReceipt::FReceiptOfferEntry& ReceiptEntry : Receipt.ReceiptOffers)
40     Перебор — for (const FPurchaseReceipt::FLineItemInfo& ReceiptEntryLine : ReceiptEntry.LineItems)
42       Объявляет — FEntitlement& Entitlement = Entitlements.Emplace_GetRef();
44       Записывает в Entitlement.EntitlementId значение ReceiptEntryLine.UniqueId
45       Записывает в Entitlement.ProductId значение ReceiptEntry.OfferId
46       Записывает в Entitlement.bRedeemed значение !ReceiptEntryLine.IsRedeemable()
47       Записывает в Entitlement.Quantity значение ReceiptEntry.Quantity
53 Возвращает Entitlements
```

<a id="sym-548802"></a>

## UE::Online::FCommerceOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 56 · function

```
void UE::Online::FCommerceOSSAdapter::PostInitialize()
```

AST · строки 56–74

```
58 Вызывает Super::PostInitialize()
60 Записывает в Auth значение Services.Get<FAuthOSSAdapter>()
61 Объявляет — IOnlineStoreV2Ptr StorePtr = GetStoreInterface();
62 Объявляет — IOnlinePurchasePtr PurchasePtr = GetPurchaseInterface();
63 Вызывает check(StorePtr.IsValid())
64 Вызывает check(PurchasePtr.IsValid())
66 Вызывает MakeMulticastAdapter(this, GetPurchaseInterface()->OnUnexpectedPurchaseReceiptDelegates, [this](const FUniqueNetId& User) { FCommerceOnPurchaseComplete Event; Event.LocalAccountId = Auth->GetAccountId(User.AsShared()); OnPurchaseCompletedEvent.Broadcast(MoveTemp(Event)); return false; // don't unbind })
```

<a id="sym-548803"></a>

## UE::Online::FCommerceOSSAdapter::PostInitialize::__anonc700d9680102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 67 · function

```
UE::Online::FCommerceOSSAdapter::PostInitialize::__anonc700d9680102(const FUniqueNetId& User)
```

Лямбда AST · строки 67–73

```
66 Захват лямбды — [this]
68 Объявляет — FCommerceOnPurchaseComplete Event;
69 Записывает в Event.LocalAccountId значение Auth->GetAccountId(User.AsShared())
70 Вызывает OnPurchaseCompletedEvent.Broadcast(MoveTemp(Event))
72 Возвращает false
```

<a id="sym-548804"></a>

## UE::Online::FCommerceOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 76 · function

```
void UE::Online::FCommerceOSSAdapter::PreShutdown()
```

Передаёт управление Super::PreShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–80

```
78 Вызывает Super::PreShutdown()
```

<a id="sym-548805"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffers

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 82 · function

```
TOnlineAsyncOpHandle<FCommerceQueryOffers> UE::Online::FCommerceOSSAdapter::QueryOffers(FCommerceQueryOffers::Params && Params)
```

AST · строки 82–107

```
84 Объявляет — TOnlineAsyncOpRef<FCommerceQueryOffers> Op = GetOp<FCommerceQueryOffers>(MoveTemp(Params));
86 Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceQueryOffers>& InAsyncOp) { IOnlineStoreV2Ptr StorePtr = GetStoreInterface(); FUniqueNetIdPtr NetId = Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId); StorePtr->QueryOffersByFilter(*NetId, FOnlineStoreFilter(), *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& Error) { if (bWasSuccessful) { WeakOp.Pin()->SetResult({}); } else { // todo: string to error WeakOp.Pin()->SetError(Errors::Unknown()); } })); }) .Enqueue(GetSerialQueue())
106 Возвращает Op->GetHandle()
```

<a id="sym-548806"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffers::__anonc700d9680202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 87 · function

```
UE::Online::FCommerceOSSAdapter::QueryOffers::__anonc700d9680202(TOnlineAsyncOp<FCommerceQueryOffers>& InAsyncOp)
```

Лямбда AST · строки 87–102

```
86 Захват лямбды — [this]
88 Объявляет — IOnlineStoreV2Ptr StorePtr = GetStoreInterface();
89 Объявляет — FUniqueNetIdPtr NetId = Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId);
90 Вызывает StorePtr->QueryOffersByFilter(*NetId, FOnlineStoreFilter(), *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& Error) { if (bWasSuccessful) { WeakOp.Pin()->SetResult({}); } else { // todo: string to error WeakOp.Pin()->SetError(Errors::Unknown()); } }))
```

<a id="sym-548807"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffers::__anonc700d9680202::__anonc700d9680302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 91 · function

```
UE::Online::FCommerceOSSAdapter::QueryOffers::__anonc700d9680202::__anonc700d9680302(bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& Error)
```

Лямбда AST · строки 91–101

```
90 Захват лямбды — [this, WeakOp = InAsyncOp.AsWeak()]
92 Если (bWasSuccessful)
94   Вызывает WeakOp.Pin()->SetResult({})
96 Иначе
99   Вызывает WeakOp.Pin()->SetError(Errors::Unknown())
```

<a id="sym-548808"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffersById

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 109 · function

```
TOnlineAsyncOpHandle<FCommerceQueryOffersById> UE::Online::FCommerceOSSAdapter::QueryOffersById(FCommerceQueryOffersById::Params && Params)
```

AST · строки 109–133

```
111 Объявляет — TOnlineAsyncOpRef<FCommerceQueryOffersById> Op = GetOp<FCommerceQueryOffersById>(MoveTemp(Params));
113 Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceQueryOffersById>& InAsyncOp) { IOnlineStoreV2Ptr StorePtr = GetStoreInterface(); FUniqueNetIdPtr NetId = Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId); StorePtr->QueryOffersById(*NetId, InAsyncOp.GetParams().OfferIds, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& Error) { if (bWasSuccessful) { WeakOp.Pin()->SetResult({ OfferIds }); } else { // todo: string to error WeakOp.Pin()->SetError(Errors::Unknown()); } })); }) .Enqueue(GetSerialQueue())
132 Возвращает Op->GetHandle()
```

<a id="sym-548809"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffersById::__anonc700d9680402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 114 · function

```
UE::Online::FCommerceOSSAdapter::QueryOffersById::__anonc700d9680402(TOnlineAsyncOp<FCommerceQueryOffersById>& InAsyncOp)
```

Лямбда AST · строки 114–129

```
113 Захват лямбды — [this]
115 Объявляет — IOnlineStoreV2Ptr StorePtr = GetStoreInterface();
116 Объявляет — FUniqueNetIdPtr NetId = Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId);
117 Вызывает StorePtr->QueryOffersById(*NetId, InAsyncOp.GetParams().OfferIds, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& Error) { if (bWasSuccessful) { WeakOp.Pin()->SetResult({ OfferIds }); } else { // todo: string to error WeakOp.Pin()->SetError(Errors::Unknown()); } }))
```

<a id="sym-548810"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffersById::__anonc700d9680402::__anonc700d9680502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 118 · function

```
UE::Online::FCommerceOSSAdapter::QueryOffersById::__anonc700d9680402::__anonc700d9680502(bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& Error)
```

Лямбда AST · строки 118–128

```
117 Захват лямбды — [this, WeakOp = InAsyncOp.AsWeak()]
119 Если (bWasSuccessful)
121   Вызывает WeakOp.Pin()->SetResult({ OfferIds })
123 Иначе
126   Вызывает WeakOp.Pin()->SetError(Errors::Unknown())
```

<a id="sym-548811"></a>

## UE::Online::FCommerceOSSAdapter::GetOffers

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 135 · function

```
TOnlineResult<FCommerceGetOffers> UE::Online::FCommerceOSSAdapter::GetOffers(FCommerceGetOffers::Params && Params)
```

AST · строки 135–153

```
137 Объявляет — IOnlineStoreV2Ptr StorePtr = GetStoreInterface();
138 Объявляет — TArray<FOnlineStoreOfferRef> OutOssOffers;
139 Объявляет — TArray<FOffer> OutOffers;
140 Вызывает StorePtr->GetOffers(OutOssOffers)
142 Если (OutOssOffers.IsEmpty())
144   Возвращает TOnlineResult<FCommerceGetOffers>(Errors::NotFound())
147 Перебор — for (const FOnlineStoreOfferRef& OssOffer : OutOssOffers)
149   Вызывает OutOffers.Add(OfferV1toV2(OssOffer))
152 Возвращает TOnlineResult<FCommerceGetOffers>({OutOffers})
```

<a id="sym-548812"></a>

## UE::Online::FCommerceOSSAdapter::GetOffersById

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 155 · function

```
TOnlineResult<FCommerceGetOffersById> UE::Online::FCommerceOSSAdapter::GetOffersById(FCommerceGetOffersById::Params && Params)
```

AST · строки 155–175

```
157 Объявляет — IOnlineStoreV2Ptr StorePtr = GetStoreInterface();
158 Объявляет — TArray<FOffer> OutOffers;
160 Перебор — for (const FOfferId& OfferId : Params.OfferIds)
162   Объявляет — TSharedPtr<FOnlineStoreOffer> Offer = StorePtr->GetOffer(OfferId);
163   Если (Offer.IsValid())
165     Вызывает OutOffers.Add(OfferV1toV2(Offer.ToSharedRef()))
169 Если (OutOffers.IsEmpty())
171   Возвращает TOnlineResult<FCommerceGetOffersById>(Errors::NotFound())
174 Возвращает TOnlineResult<FCommerceGetOffersById>({ OutOffers })
```

<a id="sym-548813"></a>

## UE::Online::FCommerceOSSAdapter::ShowStoreUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 177 · function

```
TOnlineAsyncOpHandle<FCommerceShowStoreUI> UE::Online::FCommerceOSSAdapter::ShowStoreUI(FCommerceShowStoreUI::Params && Params)
```

AST · строки 177–195

```
179 Объявляет — TOnlineAsyncOpRef<FCommerceShowStoreUI> Op = GetOp<FCommerceShowStoreUI>(MoveTemp(Params));
181 Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceShowStoreUI>& InAsyncOp) { if(!GetExternalUIInterface().IsValid()) { InAsyncOp.SetError(Errors::NotImplemented()); return; } GetExternalUIInterface()->ShowStoreUI(Auth->GetLocalUserNum(InAsyncOp.GetParams().LocalAccountId), FShowStoreParams()); InAsyncOp.SetResult({}); }) .Enqueue(GetSerialQueue())
194 Возвращает Op->GetHandle()
```

<a id="sym-548814"></a>

## UE::Online::FCommerceOSSAdapter::ShowStoreUI::__anonc700d9680602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 182 · function

```
UE::Online::FCommerceOSSAdapter::ShowStoreUI::__anonc700d9680602(TOnlineAsyncOp<FCommerceShowStoreUI>& InAsyncOp)
```

Лямбда AST · строки 182–191

```
181 Захват лямбды — [this]
183 Если (!GetExternalUIInterface().IsValid())
185   Вызывает InAsyncOp.SetError(Errors::NotImplemented())
186   Завершает вызов без значения
189 Вызывает GetExternalUIInterface()->ShowStoreUI(Auth->GetLocalUserNum(InAsyncOp.GetParams().LocalAccountId), FShowStoreParams())
190 Вызывает InAsyncOp.SetResult({})
```

<a id="sym-548815"></a>

## UE::Online::FCommerceOSSAdapter::Checkout

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 197 · function

```
TOnlineAsyncOpHandle<FCommerceCheckout> UE::Online::FCommerceOSSAdapter::Checkout(FCommerceCheckout::Params && Params)
```

AST · строки 197–231

```
199 Объявляет — TOnlineAsyncOpRef<FCommerceCheckout> Op = GetOp<FCommerceCheckout>(MoveTemp(Params));
201 Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceCheckout>& InAsyncOp) { FPurchaseCheckoutRequest CheckoutRequest; for (const FPurchaseOffer& Offer : InAsyncOp.GetParams().Offers) { CheckoutRequest.AddPurchaseOffer(FOfferNamespace(), Offer.OfferId, Offer.Quantity); } GetPurchaseInterface()->Checkout(*Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId), CheckoutRequest, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](const ::FOnlineError& Result, const TSharedRef<FPurchaseReceipt>& Receipt) mutable { if (Result.WasSuccessful()) { FCommerceCheckout::Result OpResult; OpResult.TransactionId = Receipt->TransactionId; WeakOp.Pin()->SetResult(MoveTemp(OpResult)); FCommerceOnPurchaseComplete Event; Event.LocalAccountId = WeakOp.Pin()->GetParams().LocalAccountId; OnPurchaseCompletedEvent.Broadcast(MoveTemp(Event)); } else { WeakOp.Pin()->SetError(Errors::FromOssError(Result)); } })); }) .Enqueue(GetSerialQueue())
230 Возвращает Op->GetHandle()
```

<a id="sym-548816"></a>

## UE::Online::FCommerceOSSAdapter::Checkout::__anonc700d9680702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 202 · function

```
UE::Online::FCommerceOSSAdapter::Checkout::__anonc700d9680702(TOnlineAsyncOp<FCommerceCheckout>& InAsyncOp)
```

Лямбда AST · строки 202–227

```
201 Захват лямбды — [this]
203 Объявляет — FPurchaseCheckoutRequest CheckoutRequest;
205 Перебор — for (const FPurchaseOffer& Offer : InAsyncOp.GetParams().Offers)
207   Вызывает CheckoutRequest.AddPurchaseOffer(FOfferNamespace(), Offer.OfferId, Offer.Quantity)
210 Вызывает GetPurchaseInterface()->Checkout(*Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId), CheckoutRequest, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](const ::FOnlineError& Result, const TSharedRef<FPurchaseReceipt>& Receipt) mutable { if (Result.WasSuccessful()) { FCommerceCheckout::Result OpResult; OpResult.TransactionId = Receipt->TransactionId; WeakOp.Pin()->SetResult(MoveTemp(OpResult)); FCommerceOnPurchaseComplete Event; Event.LocalAccountId = WeakOp.Pin()->GetParams().LocalAccountId; OnPurchaseCompletedEvent.Broadcast(MoveTemp(Event)); } else { WeakOp.Pin()->SetError(Errors::FromOssError(Result)); } }))
```

<a id="sym-548817"></a>

## UE::Online::FCommerceOSSAdapter::Checkout::__anonc700d9680702::__anonc700d9680802

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 211 · function

```
UE::Online::FCommerceOSSAdapter::Checkout::__anonc700d9680702::__anonc700d9680802(const ::FOnlineError& Result, const TSharedRef<FPurchaseReceipt>& Receipt)
```

Лямбда AST · строки 211–226

```
210 Захват лямбды — [this, WeakOp = InAsyncOp.AsWeak()]
212 Если (Result.WasSuccessful())
214   Объявляет — FCommerceCheckout::Result OpResult;
215   Записывает в OpResult.TransactionId значение Receipt->TransactionId
216   Вызывает WeakOp.Pin()->SetResult(MoveTemp(OpResult))
218   Объявляет — FCommerceOnPurchaseComplete Event;
219   Записывает в Event.LocalAccountId значение WeakOp.Pin()->GetParams().LocalAccountId
220   Вызывает OnPurchaseCompletedEvent.Broadcast(MoveTemp(Event))
222 Иначе
224   Вызывает WeakOp.Pin()->SetError(Errors::FromOssError(Result))
```

<a id="sym-548818"></a>

## UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 233 · function

```
TOnlineAsyncOpHandle<FCommerceQueryTransactionEntitlements> UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements(FCommerceQueryTransactionEntitlements::Params && Params)
```

AST · строки 233–270

```
235 Объявляет — TOnlineAsyncOpRef<FCommerceQueryTransactionEntitlements> Op = GetOp<FCommerceQueryTransactionEntitlements>(MoveTemp(Params));
237 Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceQueryTransactionEntitlements>& InAsyncOp) { GetPurchaseInterface()->QueryReceipts(*Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId), true, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](const ::FOnlineError& Result) mutable { if (Result.WasSuccessful()) { FCommerceQueryTransactionEntitlements::Result OpResult; TArray<FPurchaseReceipt> OutReceipts; GetPurchaseInterface()->GetReceipts(*Auth->GetUniqueNetId(WeakOp.Pin()->GetParams().LocalAccountId), OutReceipts); for (const FPurchaseReceipt& Receipt : OutReceipts) { if (Receipt.TransactionId == WeakOp.Pin()->GetParams().TransactionId) { TArray<FEntitlement> Entitlements = EntitlementV1toV2(Receipt); for (const FEntitlement& Entitlement : Entitlements) { OpResult.Entitlements.Add(Entitlement); } } } WeakOp.Pin()->SetResult(MoveTemp(OpResult)); } else { WeakOp.Pin()->SetError(Errors::FromOssError(Result)); } })); }) .Enqueue(GetSerialQueue())
269 Возвращает Op->GetHandle()
```

<a id="sym-548819"></a>

## UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements::__anonc700d9680902

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 238 · function

```
UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements::__anonc700d9680902(TOnlineAsyncOp<FCommerceQueryTransactionEntitlements>& InAsyncOp)
```

Лямбда AST · строки 238–266

```
237 Захват лямбды — [this]
239 Вызывает GetPurchaseInterface()->QueryReceipts(*Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId), true, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](const ::FOnlineError& Result) mutable { if (Result.WasSuccessful()) { FCommerceQueryTransactionEntitlements::Result OpResult; TArray<FPurchaseReceipt> OutReceipts; GetPurchaseInterface()->GetReceipts(*Auth->GetUniqueNetId(WeakOp.Pin()->GetParams().LocalAccountId), OutReceipts); for (const FPurchaseReceipt& Receipt : OutReceipts) { if (Receipt.TransactionId == WeakOp.Pin()->GetParams().TransactionId) { TArray<FEntitlement> Entitlements = EntitlementV1toV2(Receipt); for (const FEntitlement& Entitlement : Entitlements) { OpResult.Entitlements.Add(Entitlement); } } } WeakOp.Pin()->SetResult(MoveTemp(OpResult)); } else { WeakOp.Pin()->SetError(Errors::FromOssError(Result)); } }))
```

<a id="sym-548820"></a>

## UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements::__anonc700d9680902::__anonc700d9680a02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 240 · function

```
UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements::__anonc700d9680902::__anonc700d9680a02(const ::FOnlineError& Result)
```

Лямбда AST · строки 240–265

```
239 Захват лямбды — [this, WeakOp = InAsyncOp.AsWeak()]
241 Если (Result.WasSuccessful())
243   Объявляет — FCommerceQueryTransactionEntitlements::Result OpResult;
244   Объявляет — TArray<FPurchaseReceipt> OutReceipts;
245   Вызывает GetPurchaseInterface()->GetReceipts(*Auth->GetUniqueNetId(WeakOp.Pin()->GetParams().LocalAccountId), OutReceipts)
247   Перебор — for (const FPurchaseReceipt& Receipt : OutReceipts)
249     Если (Receipt.TransactionId == WeakOp.Pin()->GetParams().TransactionId)
251       Объявляет — TArray<FEntitlement> Entitlements = EntitlementV1toV2(Receipt);
252       Перебор — for (const FEntitlement& Entitlement : Entitlements)
254         Вызывает OpResult.Entitlements.Add(Entitlement)
259   Вызывает WeakOp.Pin()->SetResult(MoveTemp(OpResult))
261 Иначе
263   Вызывает WeakOp.Pin()->SetError(Errors::FromOssError(Result))
```

<a id="sym-548821"></a>

## UE::Online::FCommerceOSSAdapter::QueryEntitlements

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 272 · function

```
TOnlineAsyncOpHandle<FCommerceQueryEntitlements> UE::Online::FCommerceOSSAdapter::QueryEntitlements(FCommerceQueryEntitlements::Params && Params)
```

AST · строки 272–293

```
274 Объявляет — TOnlineAsyncOpRef<FCommerceQueryEntitlements> Op = GetOp<FCommerceQueryEntitlements>(MoveTemp(Params));
276 Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceQueryEntitlements>& InAsyncOp) { GetPurchaseInterface()->QueryReceipts(*Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId), true, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](const ::FOnlineError& Result) mutable { if (Result.WasSuccessful()) { WeakOp.Pin()->SetResult({}); } else { WeakOp.Pin()->SetError(Errors::FromOssError(Result)); } })); }) .Enqueue(GetSerialQueue())
292 Возвращает Op->GetHandle()
```

<a id="sym-548822"></a>

## UE::Online::FCommerceOSSAdapter::QueryEntitlements::__anonc700d9680b02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 277 · function

```
UE::Online::FCommerceOSSAdapter::QueryEntitlements::__anonc700d9680b02(TOnlineAsyncOp<FCommerceQueryEntitlements>& InAsyncOp)
```

Лямбда AST · строки 277–289

```
276 Захват лямбды — [this]
278 Вызывает GetPurchaseInterface()->QueryReceipts(*Auth->GetUniqueNetId(InAsyncOp.GetParams().LocalAccountId), true, *MakeDelegateAdapter(InAsyncOp, [this, WeakOp = InAsyncOp.AsWeak()](const ::FOnlineError& Result) mutable { if (Result.WasSuccessful()) { WeakOp.Pin()->SetResult({}); } else { WeakOp.Pin()->SetError(Errors::FromOssError(Result)); } }))
```

<a id="sym-548823"></a>

## UE::Online::FCommerceOSSAdapter::QueryEntitlements::__anonc700d9680b02::__anonc700d9680c02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 279 · function

```
UE::Online::FCommerceOSSAdapter::QueryEntitlements::__anonc700d9680b02::__anonc700d9680c02(const ::FOnlineError& Result)
```

Лямбда AST · строки 279–288

```
278 Захват лямбды — [this, WeakOp = InAsyncOp.AsWeak()]
280 Если (Result.WasSuccessful())
282   Вызывает WeakOp.Pin()->SetResult({})
284 Иначе
286   Вызывает WeakOp.Pin()->SetError(Errors::FromOssError(Result))
```

<a id="sym-548824"></a>

## UE::Online::FCommerceOSSAdapter::GetEntitlements

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 295 · function

```
TOnlineResult<FCommerceGetEntitlements> UE::Online::FCommerceOSSAdapter::GetEntitlements(FCommerceGetEntitlements::Params && Params)
```

AST · строки 295–311

```
297 Объявляет — FCommerceGetEntitlements::Result Result;
298 Объявляет — TArray<FPurchaseReceipt> OutReceipts;
299 Вызывает GetPurchaseInterface()->GetReceipts(*Auth->GetUniqueNetId(Params.LocalAccountId), OutReceipts)
301 Перебор — for (const FPurchaseReceipt& Receipt : OutReceipts)
303   Объявляет — TArray<FEntitlement> Entitlements = EntitlementV1toV2(Receipt);
304   Перебор — for (const FEntitlement& Entitlement : Entitlements)
306     Вызывает Result.Entitlements.Add(Entitlement)
310 Возвращает TOnlineResult<FCommerceGetEntitlements>(MoveTemp(Result))
```

<a id="sym-548825"></a>

## UE::Online::FCommerceOSSAdapter::RedeemEntitlement

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 313 · function

```
TOnlineAsyncOpHandle<FCommerceRedeemEntitlement> UE::Online::FCommerceOSSAdapter::RedeemEntitlement(FCommerceRedeemEntitlement::Params && Params)
```

AST · строки 313–318

```
315 Объявляет — TOnlineAsyncOpRef<FCommerceRedeemEntitlement> Op = GetOp<FCommerceRedeemEntitlement>(MoveTemp(Params));
316 Вызывает Op->SetError(Errors::NotImplemented())
317 Возвращает Op->GetHandle()
```

<a id="sym-548826"></a>

## UE::Online::FCommerceOSSAdapter::RetrieveS2SToken

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 320 · function

```
TOnlineAsyncOpHandle<FCommerceRetrieveS2SToken> UE::Online::FCommerceOSSAdapter::RetrieveS2SToken(FCommerceRetrieveS2SToken::Params && Params)
```

AST · строки 320–325

```
322 Объявляет — TOnlineAsyncOpRef<FCommerceRetrieveS2SToken> Op = GetOp<FCommerceRetrieveS2SToken>(MoveTemp(Params));
323 Вызывает Op->SetError(Errors::NotImplemented())
324 Возвращает Op->GetHandle()
```

<a id="sym-548827"></a>

## UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 327 · function

```
const FOnlineServicesOSSAdapter & UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter() const
```

Границы Ctags · строки 327–330

```
329 Возвращает const_cast<FCommerceOSSAdapter*>(this)->GetOnlineServicesOSSAdapter()
```

<a id="sym-548828"></a>

## UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 332 · function

```
FOnlineServicesOSSAdapter & UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter()
```

Границы Ctags · строки 332–335

```
334 Возвращает static_cast<FOnlineServicesOSSAdapter&>(Services)
```

<a id="sym-548829"></a>

## UE::Online::FCommerceOSSAdapter::GetSubsystem

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 337 · function

```
const IOnlineSubsystem & UE::Online::FCommerceOSSAdapter::GetSubsystem() const
```

Границы Ctags · строки 337–340

```
339 Возвращает GetOnlineServicesOSSAdapter().GetSubsystem()
```

<a id="sym-548830"></a>

## UE::Online::FCommerceOSSAdapter::GetPurchaseInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 342 · function

```
IOnlinePurchasePtr UE::Online::FCommerceOSSAdapter::GetPurchaseInterface() const
```

AST · строки 342–345

```
344 Возвращает GetSubsystem().GetPurchaseInterface()
```

<a id="sym-548831"></a>

## UE::Online::FCommerceOSSAdapter::GetStoreInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 347 · function

```
IOnlineStoreV2Ptr UE::Online::FCommerceOSSAdapter::GetStoreInterface() const
```

AST · строки 347–350

```
349 Возвращает GetSubsystem().GetStoreV2Interface()
```

<a id="sym-548832"></a>

## UE::Online::FCommerceOSSAdapter::GetExternalUIInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/CommerceOSSAdapter.cpp, строка 352 · function

```
IOnlineExternalUIPtr UE::Online::FCommerceOSSAdapter::GetExternalUIInterface() const
```

AST · строки 352–355

```
354 Возвращает GetSubsystem().GetExternalUIInterface()
```

<a id="sym-548833"></a>

## UE::Online::FConnectivityOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ConnectivityOSSAdapter.cpp, строка 11 · function

```
void UE::Online::FConnectivityOSSAdapter::PostInitialize()
```

AST · строки 11–72

```
13 Вызывает Super::PostInitialize()
15 Объявляет — IOnlineSubsystem& Subsystem = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem();
16 Записывает в OnConnectionStatusChangedHandle значение Subsystem.OnConnectionStatusChangedDelegates.AddLambda( [WeakThis = TWeakPtr<IConnectivity>(AsShared()), this](const FString& ServiceName, EOnlineServerConnectionStatus::Type LastConnectionStatus, EOnlineServerConnectionStatus::Type NewConnectionStatus) { TSharedPtr<IConnectivity> PinnedThis = WeakThis.Pin(); if (PinnedThis.IsValid()) { FConnectionStatusChanged Params; Params.ServiceName = ServiceName; switch (LastConnectionStatus) { case EOnlineServerConnectionStatus::Normal: case EOnlineServerConnectionStatus::Connected: Params.PreviousStatus = EOnlineServicesConnectionStatus::Connected; break; case EOnlineServerConnectionStatus::NotConnected: case EOnlineServerConnectionStatus::ConnectionDropped: case EOnlineServerConnectionStatus::NoNetworkConnection: case EOnlineServerConnectionStatus::ServiceUnavailable: case EOnlineServerConnectionStatus::UpdateRequired: case EOnlineServerConnectionStatus::ServersTooBusy: case EOnlineServerConnectionStatus::DuplicateLoginDetected: case EOnlineServerConnectionStatus::InvalidUser: case EOnlineServerConnectionStatus::NotAuthorized: case EOnlineServerConnectionStatus::InvalidSession: Params.PreviousStatus = EOnlineServicesConnectionStatus::NotConnected; break; } switch (NewConnectionStatus) { case EOnlineServerConnectionStatus::Normal: case EOnlineServerConnectionStatus::Connected: Params.CurrentStatus = EOnlineServicesConnectionStatus::Connected; break; case EOnlineServerConnectionStatus::NotConnected: case EOnlineServerConnectionStatus::ConnectionDropped: case EOnlineServerConnectionStatus::NoNetworkConnection: case EOnlineServerConnectionStatus::ServiceUnavailable: case EOnlineServerConnectionStatus::UpdateRequired: case EOnlineServerConnectionStatus::ServersTooBusy: case EOnlineServerConnectionStatus::DuplicateLoginDetected: case EOnlineServerConnectionStatus::InvalidUser: case EOnlineServerConnectionStatus::NotAuthorized: case EOnlineServerConnectionStatus::InvalidSession: Params.CurrentStatus = EOnlineServicesConnectionStatus::NotConnected; break; } CurrentStatus.Add(ServiceName, Params.CurrentStatus); OnConnectionStatusChangedEvent.Broadcast(Params); } })
```

<a id="sym-548834"></a>

## UE::Online::FConnectivityOSSAdapter::PostInitialize::__anond8702f3c0102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ConnectivityOSSAdapter.cpp, строка 18 · function

```
UE::Online::FConnectivityOSSAdapter::PostInitialize::__anond8702f3c0102(const FString& ServiceName, EOnlineServerConnectionStatus::Type LastConnectionStatus, EOnlineServerConnectionStatus::Type NewConnectionStatus)
```

Лямбда AST · строки 18–71

```
17 Захват лямбды — [WeakThis = TWeakPtr<IConnectivity>(AsShared()), this]
19 Объявляет — TSharedPtr<IConnectivity> PinnedThis = WeakThis.Pin();
20 Если (PinnedThis.IsValid())
22   Объявляет — FConnectionStatusChanged Params;
23   Записывает в Params.ServiceName значение ServiceName
25   Выбор ветви — switch (LastConnectionStatus)
27     Ветка EOnlineServerConnectionStatus::Normal
28     Ветка EOnlineServerConnectionStatus::Connected
29       Записывает в Params.PreviousStatus значение EOnlineServicesConnectionStatus::Connected
30       Выходит из ближайшего цикла или switch — break;
32     Ветка EOnlineServerConnectionStatus::NotConnected
33     Ветка EOnlineServerConnectionStatus::ConnectionDropped
34     Ветка EOnlineServerConnectionStatus::NoNetworkConnection
35     Ветка EOnlineServerConnectionStatus::ServiceUnavailable
36     Ветка EOnlineServerConnectionStatus::UpdateRequired
37     Ветка EOnlineServerConnectionStatus::ServersTooBusy
38     Ветка EOnlineServerConnectionStatus::DuplicateLoginDetected
39     Ветка EOnlineServerConnectionStatus::InvalidUser
40     Ветка EOnlineServerConnectionStatus::NotAuthorized
41     Ветка EOnlineServerConnectionStatus::InvalidSession
42       Записывает в Params.PreviousStatus значение EOnlineServicesConnectionStatus::NotConnected
43       Выходит из ближайшего цикла или switch — break;
46   Выбор ветви — switch (NewConnectionStatus)
48     Ветка EOnlineServerConnectionStatus::Normal
49     Ветка EOnlineServerConnectionStatus::Connected
50       Записывает в Params.CurrentStatus значение EOnlineServicesConnectionStatus::Connected
51       Выходит из ближайшего цикла или switch — break;
53     Ветка EOnlineServerConnectionStatus::NotConnected
54     Ветка EOnlineServerConnectionStatus::ConnectionDropped
55     Ветка EOnlineServerConnectionStatus::NoNetworkConnection
56     Ветка EOnlineServerConnectionStatus::ServiceUnavailable
57     Ветка EOnlineServerConnectionStatus::UpdateRequired
58     Ветка EOnlineServerConnectionStatus::ServersTooBusy
59     Ветка EOnlineServerConnectionStatus::DuplicateLoginDetected
60     Ветка EOnlineServerConnectionStatus::InvalidUser
61     Ветка EOnlineServerConnectionStatus::NotAuthorized
62     Ветка EOnlineServerConnectionStatus::InvalidSession
63       Записывает в Params.CurrentStatus значение EOnlineServicesConnectionStatus::NotConnected
64       Выходит из ближайшего цикла или switch — break;
67   Вызывает CurrentStatus.Add(ServiceName, Params.CurrentStatus)
69   Вызывает OnConnectionStatusChangedEvent.Broadcast(Params)
```

<a id="sym-548835"></a>

## UE::Online::FConnectivityOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ConnectivityOSSAdapter.cpp, строка 74 · function

```
void UE::Online::FConnectivityOSSAdapter::PreShutdown()
```

AST · строки 74–84

```
76 Объявляет — IOnlineSubsystem& Subsystem = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem();
77 Если (OnConnectionStatusChangedHandle.IsValid())
79   Вызывает Subsystem.OnConnectionStatusChangedDelegates.Remove(OnConnectionStatusChangedHandle)
80   Вызывает OnConnectionStatusChangedHandle.Reset()
83 Вызывает Super::PreShutdown()
```

<a id="sym-548836"></a>

## UE::Online::FConnectivityOSSAdapter::GetConnectionStatus

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ConnectivityOSSAdapter.cpp, строка 86 · function

```
TOnlineResult<FGetConnectionStatus> UE::Online::FConnectivityOSSAdapter::GetConnectionStatus(FGetConnectionStatus::Params && Params)
```

AST · строки 86–92

```
88 Объявляет — FGetConnectionStatus::Result Result;
89 Записывает в Result.Status значение CurrentStatus.FindOrAdd(Params.ServiceName, EOnlineServicesConnectionStatus::NotConnected)
91 Возвращает TOnlineResult<FGetConnectionStatus>(Result)
```

<a id="sym-548837"></a>

## UE::Online::Errors::AddOssPlatformErrorHandler

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 10 · function

```
void UE::Online::Errors::AddOssPlatformErrorHandler(TOssPlatformErrorHandler && InFunction)
```

AST · строки 10–13

```
12 Вызывает PlatformFunctions.Add(MoveTemp(InFunction))
```

<a id="sym-548838"></a>

## UE::Online::Errors::Internal_OssGetCommonError

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 16 · function

```
FOnlineError UE::Online::Errors::Internal_OssGetCommonError(FOnlineError Error,EOnlineErrorResult Result)
```

AST · строки 16–39

```
18 Выбор ветви — switch (Result)
20   Ветка EOnlineErrorResult::Success
20     Возвращает Errors::Success(Error)
21   Ветка EOnlineErrorResult::NoConnection
21     Возвращает Errors::NoConnection(Error)
22   Ветка EOnlineErrorResult::RequestFailure
22     Возвращает Errors::RequestFailure(Error)
23   Ветка EOnlineErrorResult::InvalidCreds
23     Возвращает Errors::InvalidCreds(Error)
24   Ветка EOnlineErrorResult::InvalidUser
24     Возвращает Errors::InvalidUser(Error)
25   Ветка EOnlineErrorResult::InvalidAuth
25     Возвращает Errors::InvalidAuth(Error)
26   Ветка EOnlineErrorResult::AccessDenied
26     Возвращает Errors::AccessDenied(Error)
27   Ветка EOnlineErrorResult::TooManyRequests
27     Возвращает Errors::TooManyRequests(Error)
28   Ветка EOnlineErrorResult::AlreadyPending
28     Возвращает Errors::AlreadyPending(Error)
29   Ветка EOnlineErrorResult::InvalidParams
29     Возвращает Errors::InvalidParams(Error)
30   Ветка EOnlineErrorResult::CantParse
30     Возвращает Errors::CantParse(Error)
31   Ветка EOnlineErrorResult::InvalidResults
31     Возвращает Errors::InvalidResults(Error)
32   Ветка EOnlineErrorResult::IncompatibleVersion
32     Возвращает Errors::IncompatibleVersion(Error)
33   Ветка EOnlineErrorResult::NotConfigured
33     Возвращает Errors::NotConfigured(Error)
34   Ветка EOnlineErrorResult::NotImplemented
34     Возвращает Errors::NotImplemented(Error)
35   Ветка EOnlineErrorResult::MissingInterface
35     Возвращает Errors::MissingInterface(Error)
36   Ветка EOnlineErrorResult::Canceled
36     Возвращает Errors::Cancelled(Error)
37   Ветка default
37     Возвращает Error
```

<a id="sym-548839"></a>

## UE::Online::Errors::Internal_OssWrapInner

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 41 · function

```
FOnlineError UE::Online::Errors::Internal_OssWrapInner(FOnlineError Error,const FOnlineErrorOss & Result)
```

AST · строки 41–58

```
43 Если (Result.WasSuccessful())
45   Возвращает Errors::Success(Error)
48 Перебор — for (const TOssPlatformErrorHandler& PlatformHandler : PlatformFunctions)
50   Объявляет — TOptional<FOnlineError> NewError = PlatformHandler(Error, Result);
51   Если (NewError.IsSet())
53     Возвращает Internal_OssGetCommonError(NewError.GetValue(), Result.GetErrorResult())
57 Возвращает Internal_OssGetCommonError(Error, Result.GetErrorResult())
```

<a id="sym-548840"></a>

## UE::Online::Errors::FromOssError

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 60 · function

```
FOnlineError UE::Online::Errors::FromOssError(const FOnlineErrorOss & Result)
```

AST · строки 60–77

```
62 Объявляет — FString ErrorCode;
63 Объявляет — FText ErrorMessage = Result.GetErrorMessage();
65 Если (Result.GetErrorRaw().Len() > 0)
67   Записывает в ErrorCode значение FString::Printf(TEXT("{code: %s, raw: %s}"), *Result.GetErrorCode(), *Result.GetErrorRaw())
69 Иначе
71   Записывает в ErrorCode значение Result.GetErrorCode()
74 Объявляет — FString FriendlyErrorCode = Result.GetErrorCode();
76 Возвращает Internal_OssWrapInner(FOnlineError(ErrorCode::Create(ErrorCode::Category::Oss_System, ErrorCode::Category::Oss, (uint32)Result.GetErrorResult()), MakeShared<FOnlineErrorDetails, ESPMode::ThreadSafe>(MoveTemp(FriendlyErrorCode), MoveTemp(ErrorCode), MoveTemp(ErrorMessage)), nullptr), Result)
```

<a id="sym-548841"></a>

## UE::Online::Errors::FromOssErrorCode

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 79 · function

```
FOnlineError UE::Online::Errors::FromOssErrorCode(const FString & ErrorCode)
```

AST · строки 79–156

```
81 Объявляет — EOnlineErrorResult ErrorResult = EOnlineErrorResult::FailExtended;
82 Если (ErrorCode.EndsWith(TEXT("no_connection")))
84   Записывает в ErrorResult значение EOnlineErrorResult::NoConnection
86 Иначе
86   Если (ErrorCode.EndsWith(TEXT("request_failure")))
88     Записывает в ErrorResult значение EOnlineErrorResult::RequestFailure
90   Иначе
90     Если (ErrorCode.EndsWith(TEXT("invalid_creds")))
92       Записывает в ErrorResult значение EOnlineErrorResult::InvalidCreds
94     Иначе
94       Если (ErrorCode.EndsWith(TEXT("invalid_user")))
96         Записывает в ErrorResult значение EOnlineErrorResult::InvalidUser
98       Иначе
98         Если (ErrorCode.EndsWith(TEXT("invalid_auth")))
100           Записывает в ErrorResult значение EOnlineErrorResult::InvalidAuth
102         Иначе
102           Если (ErrorCode.EndsWith(TEXT("access_denied")))
104             Записывает в ErrorResult значение EOnlineErrorResult::AccessDenied
106           Иначе
106             Если (ErrorCode.EndsWith(TEXT("too_many_requests")))
108               Записывает в ErrorResult значение EOnlineErrorResult::TooManyRequests
110             Иначе
110               Если (ErrorCode.EndsWith(TEXT("already_pending")))
112                 Записывает в ErrorResult значение EOnlineErrorResult::AlreadyPending
114               Иначе
114                 Если (ErrorCode.EndsWith(TEXT("invalid_params")))
116                   Записывает в ErrorResult значение EOnlineErrorResult::InvalidParams
118                 Иначе
118                   Если (ErrorCode.EndsWith(TEXT("cant_parse")))
120                     Записывает в ErrorResult значение EOnlineErrorResult::CantParse
122                   Иначе
122                     Если (ErrorCode.EndsWith(TEXT("invalid_results")))
124                       Записывает в ErrorResult значение EOnlineErrorResult::InvalidResults
126                     Иначе
126                       Если (ErrorCode.EndsWith(TEXT("incompatible_version")))
128                         Записывает в ErrorResult значение EOnlineErrorResult::IncompatibleVersion
130                       Иначе
130                         Если (ErrorCode.EndsWith(TEXT("not_configured")))
132                           Записывает в ErrorResult значение EOnlineErrorResult::NotConfigured
134                         Иначе
134                           Если (ErrorCode.EndsWith(TEXT("not_implemented")))
136                             Записывает в ErrorResult значение EOnlineErrorResult::NotImplemented
138                           Иначе
138                             Если (ErrorCode.EndsWith(TEXT("missing_interface")))
140                               Записывает в ErrorResult значение EOnlineErrorResult::MissingInterface
142                             Иначе
142                               Если (ErrorCode.EndsWith(TEXT("canceled")))
144                                 Записывает в ErrorResult значение EOnlineErrorResult::Canceled
146                               Иначе
146                                 Если (ErrorCode.EndsWith(TEXT("fail_extended")))
148                                   Записывает в ErrorResult значение EOnlineErrorResult::FailExtended
152 Объявляет — ::FOnlineError Result = ::FOnlineError::CreateError(FString(), ErrorResult, ErrorCode);
154 Возвращает Internal_OssWrapInner(FOnlineError(ErrorCode::Create(ErrorCode::Category::Oss_System, ErrorCode::Category::Oss, (uint32)Result.GetErrorResult()), MakeShared<FOnlineErrorDetails, ESPMode::ThreadSafe>(CopyTemp(ErrorCode), CopyTemp(ErrorCode), CopyTemp(Result.GetErrorMessage())), nullptr), Result)
```

<a id="sym-548842"></a>

## operator ==

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 160 · function

```
bool operator ==(const UE::Online::FOnlineError & Left,const FOnlineErrorOss & Right)
```

AST · строки 160–163

```
162 Возвращает Left == UE::Online::Errors::FromOssError(Right)
```

<a id="sym-548843"></a>

## operator ==

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 165 · function

```
bool operator ==(const FOnlineErrorOss & Left,const UE::Online::FOnlineError & Right)
```

AST · строки 165–168

```
167 Возвращает Right == UE::Online::Errors::FromOssError(Left)
```

<a id="sym-548844"></a>

## operator !=

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 170 · function

```
bool operator !=(const UE::Online::FOnlineError & Left,const FOnlineErrorOss & Right)
```

AST · строки 170–173

```
172 Возвращает !(Left == UE::Online::Errors::FromOssError(Right))
```

<a id="sym-548845"></a>

## operator !=

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ErrorsOSSAdapter.cpp, строка 175 · function

```
bool operator !=(const FOnlineErrorOss & Left,const UE::Online::FOnlineError & Right)
```

AST · строки 175–178

```
177 Возвращает !(Right == UE::Online::Errors::FromOssError(Left))
```

<a id="sym-548846"></a>

## UE::Online::FExternalUIOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 14 · function

```
void UE::Online::FExternalUIOSSAdapter::PostInitialize()
```

AST · строки 14–30

```
16 Вызывает Super::PostInitialize()
18 Записывает в OnExternalUIChangeHandle значение GetExternalUIInterface()->OnExternalUIChangeDelegates.AddLambda( [WeakThis = TWeakPtr<IExternalUI>(AsShared()), this](bool bIsOpening) { TSharedPtr<IExternalUI> PinnedThis = WeakThis.Pin(); if (PinnedThis.IsValid()) { FExternalUIStatusChanged StatusChanged; StatusChanged.bIsOpening = bIsOpening; OnExternalUIStatusChangedEvent.Broadcast(StatusChanged); } })
```

<a id="sym-548847"></a>

## UE::Online::FExternalUIOSSAdapter::PostInitialize::__anon9fa3f9fe0102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 20 · function

```
UE::Online::FExternalUIOSSAdapter::PostInitialize::__anon9fa3f9fe0102(bool bIsOpening)
```

Лямбда AST · строки 20–29

```
19 Захват лямбды — [WeakThis = TWeakPtr<IExternalUI>(AsShared()), this]
21 Объявляет — TSharedPtr<IExternalUI> PinnedThis = WeakThis.Pin();
22 Если (PinnedThis.IsValid())
24   Объявляет — FExternalUIStatusChanged StatusChanged;
25   Записывает в StatusChanged.bIsOpening значение bIsOpening
27   Вызывает OnExternalUIStatusChangedEvent.Broadcast(StatusChanged)
```

<a id="sym-548848"></a>

## UE::Online::FExternalUIOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 32 · function

```
void UE::Online::FExternalUIOSSAdapter::PreShutdown()
```

AST · строки 32–41

```
34 Если (OnExternalUIChangeHandle.IsValid())
36   Вызывает GetExternalUIInterface()->OnExternalUIChangeDelegates.Remove(OnExternalUIChangeHandle)
37   Вызывает OnExternalUIChangeHandle.Reset()
40 Вызывает Super::PreShutdown()
```

<a id="sym-548849"></a>

## UE::Online::FExternalUIOSSAdapter::ShowLoginUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 43 · function

```
TOnlineAsyncOpHandle<FExternalUIShowLoginUI> UE::Online::FExternalUIOSSAdapter::ShowLoginUI(FExternalUIShowLoginUI::Params && Params)
```

AST · строки 43–98

```
45 Объявляет — TSharedRef<TOnlineAsyncOp<FExternalUIShowLoginUI>> Op = GetOp<FExternalUIShowLoginUI>(MoveTemp(Params));
47 Если (!Op->IsReady())
49   Объявляет — int32 LocalUserIndex = Op->GetParams().PlatformUserId.GetInternalId();
51   Если (LocalUserIndex < 0 || LocalUserIndex >= MAX_LOCAL_PLAYERS)
53     Вызывает Op->SetError(Errors::InvalidParams())
54     Возвращает Op->GetHandle()
57   Вызывает Op->Then([this, LocalUserIndex](TOnlineAsyncOp<FExternalUIShowLoginUI>& Op) { TSharedPtr<TPromise<void>> Promise = MakeShared<TPromise<void>>(); bool bShowedUI = GetExternalUIInterface()->ShowLoginUI(LocalUserIndex, true, false, FOnLoginUIClosedDelegate::CreateLambda( [this, WeakOp = Op.AsWeak(), Promise](FUniqueNetIdPtr UniqueId, const int ControllerIndex, const ::FOnlineError& Error) { TSharedPtr<TOnlineAsyncOp<FExternalUIShowLoginUI>> PinnedOp = WeakOp.Pin(); if (PinnedOp.IsValid()) { if (Error.WasSuccessful()) { FAccountId AccountId = static_cast<FOnlineServicesOSSAdapter&>(Services).GetAccountIdRegistry().FindOrAddHandle(UniqueId.ToSharedRef()); FExternalUIShowLoginUI::Result Result = { MakeShared<FAccountInfo>() }; Result.AccountInfo->PlatformUserId = PinnedOp->GetParams().PlatformUserId; Result.AccountInfo->AccountId = AccountId; Result.AccountInfo->LoginStatus = ELoginStatus::LoggedIn; PinnedOp->SetResult(MoveTemp(Result)); } else { PinnedOp->SetError(Errors::Unknown()); // TODO: Translate v1 to v2 error } Promise->SetValue(); } } )); if (!bShowedUI) { Op.SetError(Errors::Unknown()); } return Promise->GetFuture(); }) .Enqueue(GetSerialQueue())
97 Возвращает Op->GetHandle()
```

<a id="sym-548850"></a>

## UE::Online::FExternalUIOSSAdapter::ShowLoginUI::__anon9fa3f9fe0202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 58 · function

```
UE::Online::FExternalUIOSSAdapter::ShowLoginUI::__anon9fa3f9fe0202(TOnlineAsyncOp<FExternalUIShowLoginUI>& Op)
```

Лямбда AST · строки 58–93

```
57 Захват лямбды — [this, LocalUserIndex]
59 Объявляет — TSharedPtr<TPromise<void>> Promise = MakeShared<TPromise<void>>();
60 Объявляет — bool bShowedUI = GetExternalUIInterface()->ShowLoginUI(LocalUserIndex, true, false, FOnLoginUIClosedDelegate::CreateLambda( [this, WeakOp = Op.AsWeak(), Promise](FUniqueNetIdPtr UniqueId, const int ControllerIndex, const ::FOnlineError& Error) { TSharedPtr<TOnlineAsyncOp<FExternalUIShowLoginUI>> PinnedOp = WeakOp.Pin(); if (PinnedOp.IsValid()) { if (Error.WasSuccessful()) { FAccountId AccountId = static_cast<FOnlineServicesOSSAdapter&>(Services).GetAccountIdRegistry().FindOrAddHandle(UniqueId.ToSharedRef()); FExternalUIShowLoginUI::Result Result = { MakeShared<FAccountInfo>() }; Result.AccountInfo->PlatformUserId = PinnedOp->GetParams().PlatformUserId; Result.AccountInfo->AccountId = AccountId; Result.AccountInfo->LoginStatus = ELoginStatus::LoggedIn; PinnedOp->SetResult(MoveTemp(Result)); } else { PinnedOp->SetError(Errors::Unknown()); // TODO: Translate v1 to v2 error } Promise->SetValue(); } } ));
87 Если (!bShowedUI)
89   Вызывает Op.SetError(Errors::Unknown())
92 Возвращает Promise->GetFuture()
```

<a id="sym-548851"></a>

## UE::Online::FExternalUIOSSAdapter::ShowLoginUI::__anon9fa3f9fe0202::__anon9fa3f9fe0302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 63 · function

```
UE::Online::FExternalUIOSSAdapter::ShowLoginUI::__anon9fa3f9fe0202::__anon9fa3f9fe0302(FUniqueNetIdPtr UniqueId, const int ControllerIndex, const ::FOnlineError& Error)
```

Лямбда AST · строки 63–84

```
62 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise]
64 Объявляет — TSharedPtr<TOnlineAsyncOp<FExternalUIShowLoginUI>> PinnedOp = WeakOp.Pin();
65 Если (PinnedOp.IsValid())
67   Если (Error.WasSuccessful())
69     Объявляет — FAccountId AccountId = static_cast<FOnlineServicesOSSAdapter&>(Services).GetAccountIdRegistry().FindOrAddHandle(UniqueId.ToSharedRef());
70     Объявляет — FExternalUIShowLoginUI::Result Result = { MakeShared<FAccountInfo>() };
71     Записывает в Result.AccountInfo->PlatformUserId значение PinnedOp->GetParams().PlatformUserId
72     Записывает в Result.AccountInfo->AccountId значение AccountId
73     Записывает в Result.AccountInfo->LoginStatus значение ELoginStatus::LoggedIn
75     Вызывает PinnedOp->SetResult(MoveTemp(Result))
77   Иначе
79     Вызывает PinnedOp->SetError(Errors::Unknown())
82   Вызывает Promise->SetValue()
```

<a id="sym-548852"></a>

## UE::Online::FExternalUIOSSAdapter::ShowFriendsUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 100 · function

```
TOnlineAsyncOpHandle<FExternalUIShowFriendsUI> UE::Online::FExternalUIOSSAdapter::ShowFriendsUI(FExternalUIShowFriendsUI::Params && Params)
```

AST · строки 100–129

```
102 Объявляет — TSharedRef<TOnlineAsyncOp<FExternalUIShowFriendsUI>> Op = GetOp<FExternalUIShowFriendsUI>(MoveTemp(Params));
104 Если (!Op->IsReady())
106   Объявляет — int32 LocalUserIndex = Services.Get<FAuthOSSAdapter>()->GetLocalUserNum(Op->GetParams().LocalAccountId);
108   Если (LocalUserIndex < 0 || LocalUserIndex >= MAX_LOCAL_PLAYERS)
110     Вызывает Op->SetError(Errors::InvalidParams())
111     Возвращает Op->GetHandle()
114   Вызывает Op->Then([this, LocalUserIndex](TOnlineAsyncOp<FExternalUIShowFriendsUI>& Op) { if (GetExternalUIInterface()->ShowFriendsUI(LocalUserIndex)) { Op.SetResult(FExternalUIShowFriendsUI::Result()); } else { Op.SetError(Errors::Unknown()); } }) .Enqueue(GetSerialQueue())
128 Возвращает Op->GetHandle()
```

<a id="sym-548853"></a>

## UE::Online::FExternalUIOSSAdapter::ShowFriendsUI::__anon9fa3f9fe0402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 115 · function

```
UE::Online::FExternalUIOSSAdapter::ShowFriendsUI::__anon9fa3f9fe0402(TOnlineAsyncOp<FExternalUIShowFriendsUI>& Op)
```

Лямбда AST · строки 115–124

```
114 Захват лямбды — [this, LocalUserIndex]
116 Если (GetExternalUIInterface()->ShowFriendsUI(LocalUserIndex))
118   Вызывает Op.SetResult(FExternalUIShowFriendsUI::Result())
120 Иначе
122   Вызывает Op.SetError(Errors::Unknown())
```

<a id="sym-548854"></a>

## UE::Online::FExternalUIOSSAdapter::GetExternalUIInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/ExternalUIOSSAdapter.cpp, строка 131 · function

```
IOnlineExternalUIPtr UE::Online::FExternalUIOSSAdapter::GetExternalUIInterface() const
```

AST · строки 131–134

```
133 Возвращает static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem().GetExternalUIInterface()
```

<a id="sym-548855"></a>

## UE::Online::FLeaderboardsOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 15 · function

```
void UE::Online::FLeaderboardsOSSAdapter::PostInitialize()
```

AST · строки 15–22

```
17 Вызывает Super::PostInitialize()
19 Записывает в Auth значение Services.Get<FAuthOSSAdapter>()
20 Записывает в LeaderboardsInterface значение static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem().GetLeaderboardsInterface()
21 Вызывает check(LeaderboardsInterface)
```

<a id="sym-548856"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 24 · function

```
TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

AST · строки 24–99

```
26 Объявляет — TOnlineAsyncOpRef<FReadEntriesForUsers> Op = GetOp<FReadEntriesForUsers>(MoveTemp(Params));
28 Вызывает Op->Then([this](TOnlineAsyncOp<FReadEntriesForUsers>& Op) { const FUniqueNetIdPtr LocalUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUniqueNetId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } if (Op.GetParams().AccountIds.IsEmpty() || Op.GetParams().BoardName.IsEmpty()) { Op.SetError(Errors::InvalidParams()); return MakeFulfilledPromise<void>().GetFuture(); } TArray<FUniqueNetIdRef> NetIds; for (const FAccountId& AccountId : Op.GetParams().AccountIds) { const FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(AccountId); if (!UniqueNetId) { UE_LOGF(LogOnlineServices, Warning, "Failed to get unique net id for user %ls", *ToLogString(AccountId)); Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } NetIds.Add(UniqueNetId.ToSharedRef()); } if (TOptional<FOnlineError> OnlineError = PrepareLeaderboardReadObject(Op.GetParams().BoardName)) { Op.SetError(MoveTemp(OnlineError.GetValue())); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, LeaderboardsInterface->OnLeaderboardReadCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess) mutable { if (TOnlineAsyncOpPtr<FReadEntriesForUsers> Op = WeakOp.Pin()) { if (!bSuccess) { ReadObject.Reset(); Op->SetError(Errors::Unknown()); } else { FReadEntriesForUsers::Result Result; ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries); Op->SetResult(MoveTemp(Result)); } } Promise.SetValue(); }); FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef(); if (!LeaderboardsInterface->ReadLeaderboards(NetIds, ReadObjectRef)) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Enqueue(GetSerialQueue())
98 Возвращает Op->GetHandle()
```

<a id="sym-548857"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers::__anon08bb05650102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 29 · function

```
UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers::__anon08bb05650102(TOnlineAsyncOp<FReadEntriesForUsers>& Op)
```

Лямбда AST · строки 29–95

```
28 Захват лямбды — [this]
30 Объявляет — const FUniqueNetIdPtr LocalUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
32 Если (!LocalUniqueNetId)
34   Вызывает Op.SetError(Errors::InvalidUser())
35   Возвращает MakeFulfilledPromise<void>().GetFuture()
38 Если (Op.GetParams().AccountIds.IsEmpty() || Op.GetParams().BoardName.IsEmpty())
40   Вызывает Op.SetError(Errors::InvalidParams())
41   Возвращает MakeFulfilledPromise<void>().GetFuture()
44 Объявляет — TArray<FUniqueNetIdRef> NetIds;
45 Перебор — for (const FAccountId& AccountId : Op.GetParams().AccountIds)
47   Объявляет — const FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(AccountId);
48   Если (!UniqueNetId)
50     Вызывает UE_LOGF(LogOnlineServices, Warning, "Failed to get unique net id for user %ls", *ToLogString(AccountId))
51     Вызывает Op.SetError(Errors::InvalidUser())
52     Возвращает MakeFulfilledPromise<void>().GetFuture()
55   Вызывает NetIds.Add(UniqueNetId.ToSharedRef())
58 Если (TOptional<FOnlineError> OnlineError = PrepareLeaderboardReadObject(Op.GetParams().BoardName))
60   Вызывает Op.SetError(MoveTemp(OnlineError.GetValue()))
61   Возвращает MakeFulfilledPromise<void>().GetFuture()
64 Объявляет — TPromise<void> Promise;
65 Объявляет — TFuture<void> Future = Promise.GetFuture();
67 Вызывает MakeMulticastAdapter(this, LeaderboardsInterface->OnLeaderboardReadCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess) mutable { if (TOnlineAsyncOpPtr<FReadEntriesForUsers> Op = WeakOp.Pin()) { if (!bSuccess) { ReadObject.Reset(); Op->SetError(Errors::Unknown()); } else { FReadEntriesForUsers::Result Result; ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries); Op->SetResult(MoveTemp(Result)); } } Promise.SetValue(); })
87 Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
88 Если (!LeaderboardsInterface->ReadLeaderboards(NetIds, ReadObjectRef))
90   Вызывает Op.SetError(Errors::Unknown())
91   Возвращает MakeFulfilledPromise<void>().GetFuture()
94 Возвращает Future
```

<a id="sym-548858"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers::__anon08bb05650102::__anon08bb05650202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 69 · function

```
UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers::__anon08bb05650102::__anon08bb05650202(bool bSuccess)
```

Лямбда AST · строки 69–85

```
68 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
70 Если (TOnlineAsyncOpPtr<FReadEntriesForUsers> Op = WeakOp.Pin())
72   Если (!bSuccess)
74     Вызывает ReadObject.Reset()
75     Вызывает Op->SetError(Errors::Unknown())
77   Иначе
79     Объявляет — FReadEntriesForUsers::Result Result;
80     Вызывает ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries)
81     Вызывает Op->SetResult(MoveTemp(Result))
84 Вызывает Promise.SetValue()
```

<a id="sym-548859"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 101 · function

```
TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

AST · строки 101–161

```
103 Объявляет — TOnlineAsyncOpRef<FReadEntriesAroundRank> Op = GetOp<FReadEntriesAroundRank>(MoveTemp(Params));
105 Вызывает Op->Then([this](TOnlineAsyncOp<FReadEntriesAroundRank>& Op) { const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } if (Op.GetParams().Limit == 0 || Op.GetParams().BoardName.IsEmpty()) { Op.SetError(Errors::InvalidParams()); return MakeFulfilledPromise<void>().GetFuture(); } if (TOptional<FOnlineError> OnlineError = PrepareLeaderboardReadObject(Op.GetParams().BoardName)) { Op.SetError(MoveTemp(OnlineError.GetValue())); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, LeaderboardsInterface->OnLeaderboardReadCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess) mutable { if (TOnlineAsyncOpPtr<FReadEntriesAroundRank> Op = WeakOp.Pin()) { if (!bSuccess) { ReadObject.Reset(); Op->SetError(Errors::Unknown()); } else { FReadEntriesAroundRank::Result Result; ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries); Op->SetResult(MoveTemp(Result)); } } Promise.SetValue(); }); FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef(); if (!LeaderboardsInterface->ReadLeaderboardsAroundRank(Op.GetParams().Rank, Op.GetParams().Limit, ReadObjectRef)) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Enqueue(GetSerialQueue())
160 Возвращает Op->GetHandle()
```

<a id="sym-548860"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank::__anon08bb05650302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 106 · function

```
UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank::__anon08bb05650302(TOnlineAsyncOp<FReadEntriesAroundRank>& Op)
```

Лямбда AST · строки 106–157

```
105 Захват лямбды — [this]
107 Объявляет — const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
108 Если (!LocalUserId)
110   Вызывает Op.SetError(Errors::InvalidUser())
111   Возвращает MakeFulfilledPromise<void>().GetFuture()
114 Если (Op.GetParams().Limit == 0 || Op.GetParams().BoardName.IsEmpty())
116   Вызывает Op.SetError(Errors::InvalidParams())
117   Возвращает MakeFulfilledPromise<void>().GetFuture()
120 Если (TOptional<FOnlineError> OnlineError = PrepareLeaderboardReadObject(Op.GetParams().BoardName))
122   Вызывает Op.SetError(MoveTemp(OnlineError.GetValue()))
123   Возвращает MakeFulfilledPromise<void>().GetFuture()
126 Объявляет — TPromise<void> Promise;
127 Объявляет — TFuture<void> Future = Promise.GetFuture();
129 Вызывает MakeMulticastAdapter(this, LeaderboardsInterface->OnLeaderboardReadCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess) mutable { if (TOnlineAsyncOpPtr<FReadEntriesAroundRank> Op = WeakOp.Pin()) { if (!bSuccess) { ReadObject.Reset(); Op->SetError(Errors::Unknown()); } else { FReadEntriesAroundRank::Result Result; ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries); Op->SetResult(MoveTemp(Result)); } } Promise.SetValue(); })
149 Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
150 Если (!LeaderboardsInterface->ReadLeaderboardsAroundRank(Op.GetParams().Rank, Op.GetParams().Limit, ReadObjectRef))
152   Вызывает Op.SetError(Errors::Unknown())
153   Возвращает MakeFulfilledPromise<void>().GetFuture()
156 Возвращает Future
```

<a id="sym-548861"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank::__anon08bb05650302::__anon08bb05650402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 131 · function

```
UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank::__anon08bb05650302::__anon08bb05650402(bool bSuccess)
```

Лямбда AST · строки 131–147

```
130 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
132 Если (TOnlineAsyncOpPtr<FReadEntriesAroundRank> Op = WeakOp.Pin())
134   Если (!bSuccess)
136     Вызывает ReadObject.Reset()
137     Вызывает Op->SetError(Errors::Unknown())
139   Иначе
141     Объявляет — FReadEntriesAroundRank::Result Result;
142     Вызывает ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries)
143     Вызывает Op->SetResult(MoveTemp(Result))
146 Вызывает Promise.SetValue()
```

<a id="sym-548862"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 163 · function

```
TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

AST · строки 163–230

```
165 Объявляет — TOnlineAsyncOpRef<FReadEntriesAroundUser> Op = GetOp<FReadEntriesAroundUser>(MoveTemp(Params));
167 Вызывает Op->Then([this](TOnlineAsyncOp<FReadEntriesAroundUser>& Op) { const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } const FUniqueNetIdPtr TargetUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().AccountId); if (!TargetUniqueNetId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } if (Op.GetParams().Limit == 0 || Op.GetParams().BoardName.IsEmpty()) { Op.SetError(Errors::InvalidParams()); return MakeFulfilledPromise<void>().GetFuture(); } if (TOptional<FOnlineError> OnlineError = PrepareLeaderboardReadObject(Op.GetParams().BoardName)) { Op.SetError(MoveTemp(OnlineError.GetValue())); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, LeaderboardsInterface->OnLeaderboardReadCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess) mutable { if (TOnlineAsyncOpPtr<FReadEntriesAroundUser> Op = WeakOp.Pin()) { if (!bSuccess) { ReadObject.Reset(); Op->SetError(Errors::Unknown()); } else { FReadEntriesAroundUser::Result Result; ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries); Op->SetResult(MoveTemp(Result)); } } Promise.SetValue(); }); FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef(); if (!LeaderboardsInterface->ReadLeaderboardsAroundUser(TargetUniqueNetId.ToSharedRef(), Op.GetParams().Limit, ReadObjectRef)) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Enqueue(GetSerialQueue())
229 Возвращает Op->GetHandle()
```

<a id="sym-548863"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser::__anon08bb05650502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 168 · function

```
UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser::__anon08bb05650502(TOnlineAsyncOp<FReadEntriesAroundUser>& Op)
```

Лямбда AST · строки 168–226

```
167 Захват лямбды — [this]
169 Объявляет — const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
170 Если (!LocalUserId)
172   Вызывает Op.SetError(Errors::InvalidUser())
173   Возвращает MakeFulfilledPromise<void>().GetFuture()
176 Объявляет — const FUniqueNetIdPtr TargetUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().AccountId);
177 Если (!TargetUniqueNetId)
179   Вызывает Op.SetError(Errors::InvalidUser())
180   Возвращает MakeFulfilledPromise<void>().GetFuture()
183 Если (Op.GetParams().Limit == 0 || Op.GetParams().BoardName.IsEmpty())
185   Вызывает Op.SetError(Errors::InvalidParams())
186   Возвращает MakeFulfilledPromise<void>().GetFuture()
189 Если (TOptional<FOnlineError> OnlineError = PrepareLeaderboardReadObject(Op.GetParams().BoardName))
191   Вызывает Op.SetError(MoveTemp(OnlineError.GetValue()))
192   Возвращает MakeFulfilledPromise<void>().GetFuture()
195 Объявляет — TPromise<void> Promise;
196 Объявляет — TFuture<void> Future = Promise.GetFuture();
198 Вызывает MakeMulticastAdapter(this, LeaderboardsInterface->OnLeaderboardReadCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess) mutable { if (TOnlineAsyncOpPtr<FReadEntriesAroundUser> Op = WeakOp.Pin()) { if (!bSuccess) { ReadObject.Reset(); Op->SetError(Errors::Unknown()); } else { FReadEntriesAroundUser::Result Result; ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries); Op->SetResult(MoveTemp(Result)); } } Promise.SetValue(); })
218 Объявляет — FOnlineLeaderboardReadRef ReadObjectRef = ReadObject.ToSharedRef();
219 Если (!LeaderboardsInterface->ReadLeaderboardsAroundUser(TargetUniqueNetId.ToSharedRef(), Op.GetParams().Limit, ReadObjectRef))
221   Вызывает Op.SetError(Errors::Unknown())
222   Возвращает MakeFulfilledPromise<void>().GetFuture()
225 Возвращает Future
```

<a id="sym-548864"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser::__anon08bb05650502::__anon08bb05650602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 200 · function

```
UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser::__anon08bb05650502::__anon08bb05650602(bool bSuccess)
```

Лямбда AST · строки 200–216

```
199 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
201 Если (TOnlineAsyncOpPtr<FReadEntriesAroundUser> Op = WeakOp.Pin())
203   Если (!bSuccess)
205     Вызывает ReadObject.Reset()
206     Вызывает Op->SetError(Errors::Unknown())
208   Иначе
210     Объявляет — FReadEntriesAroundUser::Result Result;
211     Вызывает ReadLeaderboardsResultFromV1ToV2(Op->GetParams().BoardName, Result.Entries)
212     Вызывает Op->SetResult(MoveTemp(Result))
215 Вызывает Promise.SetValue()
```

<a id="sym-548865"></a>

## UE::Online::FLeaderboardsOSSAdapter::PrepareLeaderboardReadObject

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 232 · function

```
TOptional<FOnlineError> UE::Online::FLeaderboardsOSSAdapter::PrepareLeaderboardReadObject(const FString & BoardName)
```

AST · строки 232–248

```
234 Объявляет — TOptional<FOnlineError> OnlineError;
236 Если (ReadObject)
238   Записывает в OnlineError значение Errors::AlreadyPending()
240 Иначе
242   Записывает в ReadObject значение MakeShareable(new FOnlineLeaderboardRead())
243   Записывает в ReadObject->SortedColumn значение BoardName
244   Записывает в ReadObject->LeaderboardName значение BoardName
247 Возвращает OnlineError
```

<a id="sym-548866"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadLeaderboardsResultFromV1ToV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/LeaderboardsOSSAdapter.cpp, строка 250 · function

```
void UE::Online::FLeaderboardsOSSAdapter::ReadLeaderboardsResultFromV1ToV2(const FString & BoardName,TArray<FLeaderboardEntry> & OutEntries)
```

AST · строки 250–262

```
252 Перебор — for (const FOnlineStatsRow& OnlineStatsRow : ReadObject->Rows)
254   Объявляет — const FVariantData* VariantData = OnlineStatsRow.Columns.Find(*BoardName);
255   Объявляет — FLeaderboardEntry& LeaderboardEntry = OutEntries.Emplace_GetRef();
256   Записывает в LeaderboardEntry.AccountId значение Auth->GetAccountId(OnlineStatsRow.PlayerId.ToSharedRef())
257   Записывает в LeaderboardEntry.Rank значение OnlineStatsRow.Rank
258   Вызывает VariantData->GetValue(LeaderboardEntry.Score)
261 Вызывает ReadObject.Reset()
```

<a id="sym-548867"></a>

## UE::Online::FOnlineServicesOSSAdapter::FOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapter.cpp, строка 27 · function

```
UE::Online::FOnlineServicesOSSAdapter::FOnlineServicesOSSAdapter(EOnlineServices InServicesType,const FString & InServiceConfigName,FName InInstanceName,IOnlineSubsystem * InSubsystem)
```

AST · строки 27–32

```
28 Инициализирует — : FOnlineServicesCommon(InServiceConfigName, InInstanceName, NAME_None) , ServicesType(InServicesType) , Subsystem(InSubsystem)
31 Пустое тело функции.
```

<a id="sym-548868"></a>

## UE::Online::FOnlineServicesOSSAdapter::RegisterComponents

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapter.cpp, строка 34 · function

```
void UE::Online::FOnlineServicesOSSAdapter::RegisterComponents()
```

AST · строки 34–87

```
36 Вызывает Components.Register<FAuthOSSAdapter>(*this)
37 Вызывает Components.Register<FConnectivityOSSAdapter>(*this)
39 Если (Subsystem->GetLeaderboardsInterface().IsValid())
41   Вызывает Components.Register<FLeaderboardsOSSAdapter>(*this)
44 Вызывает Components.Register<FPresenceOSSAdapter>(*this)
45 Вызывает Components.Register<FPrivilegesOSSAdapter>(*this)
47 Если (Subsystem->GetStatsInterface().IsValid())
49   Вызывает Components.Register<FStatsOSSAdapter>(*this)
52 Если (Subsystem->GetFriendsInterface().IsValid())
54   Вызывает Components.Register<FSocialOSSAdapter>(*this)
57 Если (Subsystem->GetSessionInterface().IsValid())
59   Вызывает Components.Register<FSessionsOSSAdapter>(*this)
61 Если (Subsystem->GetAchievementsInterface().IsValid())
63   Вызывает Components.Register<FAchievementsOSSAdapter>(*this)
65 Если (Subsystem->GetExternalUIInterface().IsValid())
67   Вызывает Components.Register<FExternalUIOSSAdapter>(*this)
69 Если (Subsystem->GetTitleFileInterface().IsValid())
71   Вызывает Components.Register<FTitleFileOSSAdapter>(*this)
73 Если (Subsystem->GetUserCloudInterface().IsValid())
75   Вызывает Components.Register<FUserFileOSSAdapter>(*this)
77 Если (Subsystem->GetUserInterface().IsValid())
79   Вызывает Components.Register<FUserInfoOSSAdapter>(*this)
81 Если (Subsystem->GetPurchaseInterface().IsValid() && Subsystem->GetStoreV2Interface().IsValid())
83   Вызывает Components.Register<FCommerceOSSAdapter>(*this)
86 Вызывает FOnlineServicesCommon::RegisterComponents()
```

<a id="sym-548869"></a>

## UE::Online::FOnlineServicesOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapter.cpp, строка 89 · function

```
void UE::Online::FOnlineServicesOSSAdapter::Initialize()
```

AST · строки 89–99

```
91 Записывает в AccountIdRegistry значение static_cast<FOnlineAccountIdRegistryOSSAdapter*>(FOnlineIdRegistryRegistry::Get().GetAccountIdRegistry(ServicesType))
93 Если (FOnlineServicesOSSAdapterModule* OSSAdapterModule = FModuleManager::GetModulePtr<FOnlineServicesOSSAdapterModule>("OnlineServicesOSSAdapter"))
95   Вызывает OSSAdapterModule->RegisterOSSAdapter(StaticCastSharedPtr<FOnlineServicesOSSAdapter>(AsShared().ToSharedPtr()))
98 Вызывает FOnlineServicesCommon::Initialize()
```

<a id="sym-548870"></a>

## UE::Online::FOnlineServicesOSSAdapter::GetResolvedConnectString

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapter.cpp, строка 101 · function

```
TOnlineResult<FGetResolvedConnectString> UE::Online::FOnlineServicesOSSAdapter::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

AST · строки 101–107

```
103 Объявляет — FSessionsOSSAdapter* SessionsOSSAdapter = Get<FSessionsOSSAdapter>();
104 Вызывает check(SessionsOSSAdapter)
106 Возвращает SessionsOSSAdapter->GetResolvedConnectString(Params)
```

<a id="sym-548871"></a>

## UE::Online::FOnlineServicesFactoryOSSAdapter::FOnlineServicesFactoryOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 51 · function

```
UE::Online::FOnlineServicesFactoryOSSAdapter::FOnlineServicesFactoryOSSAdapter(const FOSSAdapterService & InConfig)
```

AST · строки 51–54

```
52 Инициализирует — : Config(InConfig)
53 Пустое тело функции.
```

<a id="sym-548872"></a>

## UE::Online::FOnlineServicesFactoryOSSAdapter::~FOnlineServicesFactoryOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 56 · function

```
UE::Online::FOnlineServicesFactoryOSSAdapter::~FOnlineServicesFactoryOSSAdapter()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-548873"></a>

## UE::Online::FOnlineServicesFactoryOSSAdapter::Create

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 57 · function

```
TSharedPtr<IOnlineServices> UE::Online::FOnlineServicesFactoryOSSAdapter::Create(FName InInstanceName,FName)
```

AST · строки 57–69

```
59 Объявляет — FName CombinedInstanceName = InInstanceName.IsNone() ? (/*NoSuffix*/Config.OnlineSubsystem) : FName(*FString::Printf(TEXT("%s:%s"), *Config.OnlineSubsystem.ToString(), *InInstanceName.ToString()));
60 Объявляет — IOnlineSubsystem* Subsystem = IOnlineSubsystem::Get(CombinedInstanceName);
61 Если (Subsystem != nullptr)
63   Возвращает MakeShared<FOnlineServicesOSSAdapter>(Config.Service, Config.ConfigName, InInstanceName, Subsystem)
65 Иначе
67   Возвращает nullptr
```

<a id="sym-548874"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::StartupModule

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 74 · function

```
void UE::Online::FOnlineServicesOSSAdapterModule::StartupModule()
```

AST · строки 74–105

```
76 Объявляет — FOnlineConfigProviderGConfig ConfigProvider(GEngineIni);
77 Объявляет — FOSSAdapterConfig Config;
78 Если (LoadConfig(ConfigProvider, TEXT("OnlineServices.OSSAdapter"), Config))
80   Записывает в CachedServices значение Config.Services
81   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
82   Если (!CachedServices.IsEmpty())
84     Вызывает ModuleManager.LoadModule(TEXT("OnlineSubsystem"))
87   Перебор — for (const FOSSAdapterService& ServiceConfig : CachedServices)
89     Если (IOnlineSubsystem::IsEnabled(ServiceConfig.OnlineSubsystem))
91       Объявляет — const FName SubsystemName(FString::Printf(TEXT("OnlineSubsystem%s"), *ServiceConfig.OnlineSubsystem.ToString()));
92       Если (!ModuleManager.IsModuleLoaded(SubsystemName))
94         Вызывает ModuleManager.LoadModule(SubsystemName)
96       Вызывает FOnlineServicesRegistry::Get().RegisterServicesFactory(ServiceConfig.Service, MakeUnique<FOnlineServicesFactoryOSSAdapter>(ServiceConfig), ServiceConfig.Priority)
97       Вызывает FOnlineIdRegistryRegistry::Get().RegisterAccountIdRegistry(ServiceConfig.Service, new FOnlineAccountIdRegistryOSSAdapter(ServiceConfig.Service), ServiceConfig.Priority)
98       Вызывает FOnlineIdRegistryRegistry::Get().RegisterSessionIdRegistry(ServiceConfig.Service, new FOnlineSessionIdRegistryOSSAdapter(ServiceConfig.Service), ServiceConfig.Priority)
99       Вызывает FOnlineIdRegistryRegistry::Get().RegisterSessionInviteIdRegistry(ServiceConfig.Service, new FOnlineSessionInviteIdRegistryOSSAdapter(ServiceConfig.Service), ServiceConfig.Priority)
104 Записывает в OnSubsystemPreReloadHandle значение FOnlineSubsystemDelegates::OnDefaultOnlineSubsystemPreReloaded.AddRaw(this, &FOnlineServicesOSSAdapterModule::OnSubsystemPreReload)
```

<a id="sym-548875"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::ShutdownModule

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 107 · function

```
void UE::Online::FOnlineServicesOSSAdapterModule::ShutdownModule()
```

AST · строки 107–119

```
109 Перебор — for (FOSSAdapterService& ServiceConfig : CachedServices)
111   Вызывает FOnlineServicesRegistry::Get().UnregisterServicesFactory(ServiceConfig.Service, ServiceConfig.Priority)
112   Вызывает FOnlineIdRegistryRegistry::Get().UnregisterAccountIdRegistry(ServiceConfig.Service, ServiceConfig.Priority)
113   Вызывает FOnlineIdRegistryRegistry::Get().UnregisterSessionIdRegistry(ServiceConfig.Service, ServiceConfig.Priority)
114   Вызывает FOnlineIdRegistryRegistry::Get().UnregisterSessionInviteIdRegistry(ServiceConfig.Service, ServiceConfig.Priority)
116 Вызывает CachedServices.Empty()
117 Вызывает FOnlineSubsystemDelegates::OnDefaultOnlineSubsystemPreReloaded.Remove(OnSubsystemPreReloadHandle)
118 Вызывает OnSubsystemPreReloadHandle.Reset()
```

<a id="sym-548876"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::GetAllAdapters

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 121 · function

```
void UE::Online::FOnlineServicesOSSAdapterModule::GetAllAdapters(TArray<TSharedPtr<FOnlineServicesOSSAdapter>> & OutOSSAdapters)
```

AST · строки 121–134

```
123 Цикл — for (int32 AdapterIdx = OSSAdapters.Num() - 1; AdapterIdx >= 0; AdapterIdx--)
125   Если (TSharedPtr<FOnlineServicesOSSAdapter> OSSAdapter = OSSAdapters[AdapterIdx].Pin())
127     Вызывает OutOSSAdapters.Add(OSSAdapter)
129   Иначе
131     Вызывает OSSAdapters.RemoveAtSwap(AdapterIdx)
```

<a id="sym-548877"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::RegisterOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 136 · function

```
void UE::Online::FOnlineServicesOSSAdapterModule::RegisterOSSAdapter(const TSharedPtr<FOnlineServicesOSSAdapter> OnlineServicesOSSAdapter)
```

Передаёт управление OSSAdapters.Add с аргументами OnlineServicesOSSAdapter. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает OSSAdapters.Add(OnlineServicesOSSAdapter)
```

<a id="sym-548878"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::OnSubsystemPreReload

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 141 · function

```
void UE::Online::FOnlineServicesOSSAdapterModule::OnSubsystemPreReload(IOnlineSubsystem * OnlineSubsystem)
```

AST · строки 141–154

```
143 Объявляет — TArray<TSharedPtr<FOnlineServicesOSSAdapter>> OutOnlineServices;
144 Вызывает GetAllAdapters(OutOnlineServices)
146 Перебор — for (const TSharedPtr<FOnlineServicesOSSAdapter>& OnlineServiceOSSAdapter : OutOnlineServices)
148   Если (&OnlineServiceOSSAdapter->GetSubsystem() == OnlineSubsystem)
150     Вызывает DestroyService(OnlineServiceOSSAdapter->GetServicesProvider(), OnlineServiceOSSAdapter->GetInstanceName(), OnlineServiceOSSAdapter->GetInstanceConfigName())
```

<a id="sym-548879"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/OnlineServicesOSSAdapterModule.cpp, строка 158 · prototype

```
IMPLEMENT_MODULE(UE::Online::FOnlineServicesOSSAdapterModule,OnlineServicesOSSAdapter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-548880"></a>

## UE::Online::FPresenceOSSAdapter::StatusV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 17 · function

```
EUserPresenceStatus UE::Online::FPresenceOSSAdapter::StatusV1toV2(EOnlinePresenceState::Type Status)
```

AST · строки 17–34

```
19 Выбор ветви — switch (Status)
21   Ветка EOnlinePresenceState::Online
22     Возвращает EUserPresenceStatus::Online
23   Ветка EOnlinePresenceState::Offline
24     Возвращает EUserPresenceStatus::Offline
25   Ветка EOnlinePresenceState::Away
26     Возвращает EUserPresenceStatus::Away
27   Ветка EOnlinePresenceState::ExtendedAway
28     Возвращает EUserPresenceStatus::ExtendedAway
29   Ветка EOnlinePresenceState::DoNotDisturb
30     Возвращает EUserPresenceStatus::DoNotDisturb
31   Ветка default
32     Возвращает EUserPresenceStatus::Unknown
```

<a id="sym-548881"></a>

## UE::Online::FPresenceOSSAdapter::StatusV2toV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 36 · function

```
EOnlinePresenceState::Type UE::Online::FPresenceOSSAdapter::StatusV2toV1(EUserPresenceStatus Status)
```

AST · строки 36–53

```
38 Выбор ветви — switch (Status)
40   Ветка EUserPresenceStatus::Offline
41     Возвращает EOnlinePresenceState::Offline
42   Ветка EUserPresenceStatus::Online
43     Возвращает EOnlinePresenceState::Online
44   Ветка EUserPresenceStatus::Away
45     Возвращает EOnlinePresenceState::Away
46   Ветка EUserPresenceStatus::ExtendedAway
47     Возвращает EOnlinePresenceState::ExtendedAway
48   Ветка EUserPresenceStatus::DoNotDisturb
49     Возвращает EOnlinePresenceState::DoNotDisturb
50   Ветка default
51     Возвращает EOnlinePresenceState::Offline
```

<a id="sym-548882"></a>

## UE::Online::GameStatusV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 55 · function

```
EUserPresenceGameStatus UE::Online::GameStatusV1toV2(FOnlineUserPresence & Presence)
```

AST · строки 55–69

```
57 Если (Presence.bIsPlayingThisGame)
59   Возвращает EUserPresenceGameStatus::PlayingThisGame
61 Иначе
61   Если (Presence.bIsPlaying)
63     Возвращает EUserPresenceGameStatus::PlayingOtherGame
65   Иначе
67     Возвращает EUserPresenceGameStatus::Unknown
```

<a id="sym-548883"></a>

## UE::Online::PropertiesV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 71 · function

```
void UE::Online::PropertiesV1toV2(FOnlineKeyValuePairs<FPresenceKey,FVariantData> & PropertiesIn,TMap<FString,FPresenceProperty> & PropertiesOut)
```

AST · строки 71–81

```
73 Перебор — for (const TPair<FPresenceKey, FVariantData>& Pair : PropertiesIn)
75   Объявляет — FPresenceProperty Value;
77   Вызывает Value.Set<FString>(Pair.Value.ToString())
79   Вызывает PropertiesOut.Add(Pair.Key, Value)
```

<a id="sym-548884"></a>

## UE::Online::PropertiesV2toV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 83 · function

```
void UE::Online::PropertiesV2toV1(TMap<FString,FPresenceProperty> PropertiesIn,FOnlineKeyValuePairs<FPresenceKey,FVariantData> & PropertiesOut)
```

AST · строки 83–91

```
85 Перебор — for (const TPair<FString, FPresenceProperty>& Pair : PropertiesIn)
87   Объявляет — FVariantData Data;
88   Вызывает Data.SetValue(Pair.Value.Get<FString>())
89   Вызывает PropertiesOut.Add(Pair.Key, Data)
```

<a id="sym-548885"></a>

## UE::Online::FPresenceOSSAdapter::PresenceV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 93 · function

```
TSharedRef<FUserPresence> UE::Online::FPresenceOSSAdapter::PresenceV1toV2(FAccountId AccountId,FOnlineUserPresence & Presence)
```

AST · строки 93–106

```
95 Объявляет — TSharedRef<FUserPresence> PresenceV2 = MakeShared<FUserPresence>();
97 Записывает в PresenceV2->AccountId значение AccountId
98 Записывает в PresenceV2->Status значение StatusV1toV2(Presence.Status.State)
99 Записывает в PresenceV2->GameStatus значение GameStatusV1toV2(Presence)
100 Записывает в PresenceV2->Joinability значение (Presence.bIsJoinable) ? EUserPresenceJoinability::Public : EUserPresenceJoinability::Private
101 Записывает в PresenceV2->StatusString значение Presence.Status.StatusStr
102 Записывает в PresenceV2->RichPresenceString значение Presence.Status.StatusStr
103 Вызывает PropertiesV1toV2(Presence.Status.Properties, PresenceV2->Properties)
105 Возвращает PresenceV2
```

<a id="sym-548886"></a>

## UE::Online::FPresenceOSSAdapter::PresenceV2toV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 108 · function

```
TSharedRef<FOnlineUserPresence> UE::Online::FPresenceOSSAdapter::PresenceV2toV1(FUserPresence & Presence)
```

AST · строки 108–121

```
110 Объявляет — TSharedRef<FOnlineUserPresence> PresenceV1 = MakeShared<FOnlineUserPresence>();
112 Записывает в PresenceV1->bIsOnline значение (Presence.Status == EUserPresenceStatus::Online) ? 1 : 0
113 Записывает в PresenceV1->bIsPlaying значение (Presence.GameStatus != EUserPresenceGameStatus::Unknown) ? 1 : 0
114 Записывает в PresenceV1->bIsPlayingThisGame значение (Presence.GameStatus == EUserPresenceGameStatus::PlayingThisGame) ? 1 : 0
115 Записывает в PresenceV1->bIsJoinable значение (Presence.Joinability == EUserPresenceJoinability::Public) ? 1 : 0
116 Записывает в PresenceV1->Status.StatusStr значение Presence.StatusString
117 Записывает в PresenceV1->Status.State значение StatusV2toV1(Presence.Status)
118 Вызывает PropertiesV2toV1(Presence.Properties, PresenceV1->Status.Properties)
120 Возвращает PresenceV1
```

<a id="sym-548887"></a>

## UE::Online::FPresenceOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 123 · function

```
void UE::Online::FPresenceOSSAdapter::PostInitialize()
```

AST · строки 123–127

```
125 Записывает в Auth значение Services.Get<FAuthOSSAdapter>()
126 Записывает в PresenceInt значение static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem().GetPresenceInterface()
```

<a id="sym-548888"></a>

## UE::Online::FPresenceOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 129 · function

```
void UE::Online::FPresenceOSSAdapter::PreShutdown()
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-548889"></a>

## UE::Online::FPresenceOSSAdapter::QueryPresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 133 · function

```
TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceOSSAdapter::QueryPresence(FQueryPresence::Params && Params)
```

AST · строки 133–173

```
135 Объявляет — TOnlineAsyncOpRef<FQueryPresence> Op = GetOp<FQueryPresence>(MoveTemp(Params));
137 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryPresence>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); const FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (UniqueNetId) { PresenceInt->QueryPresence(*UniqueNetId, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FQueryPresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FQueryPresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); })); } else { Promise.EmplaceValue(); } return Future; }) .Enqueue(GetSerialQueue())
172 Возвращает Op->GetHandle()
```

<a id="sym-548890"></a>

## UE::Online::FPresenceOSSAdapter::QueryPresence::__anon0564fd920102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 138 · function

```
UE::Online::FPresenceOSSAdapter::QueryPresence::__anon0564fd920102(TOnlineAsyncOp<FQueryPresence>& Op)
```

Лямбда AST · строки 138–169

```
137 Захват лямбды — [this]
139 Объявляет — TPromise<void> Promise;
140 Объявляет — TFuture<void> Future = Promise.GetFuture();
142 Объявляет — const FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
143 Если (UniqueNetId)
145   Вызывает PresenceInt->QueryPresence(*UniqueNetId, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FQueryPresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FQueryPresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); }))
163 Иначе
165   Вызывает Promise.EmplaceValue()
168 Возвращает Future
```

<a id="sym-548891"></a>

## UE::Online::FPresenceOSSAdapter::QueryPresence::__anon0564fd920102::__anon0564fd920202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 146 · function

```
UE::Online::FPresenceOSSAdapter::QueryPresence::__anon0564fd920102::__anon0564fd920202(const FUniqueNetId& UserId, const bool bWasSuccessful)
```

Лямбда AST · строки 146–161

```
145 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
147 Если (TOnlineAsyncOpPtr<FQueryPresence> StrongOp = WeakOp.Pin())
149   Если (bWasSuccessful)
151     Объявляет — FQueryPresence::Result Result;
152     Вызывает StrongOp->SetResult(MoveTemp(Result))
154   Иначе
156     Вызывает StrongOp->SetError(Errors::Unknown())
160 Вызывает Promise.EmplaceValue()
```

<a id="sym-548892"></a>

## UE::Online::FPresenceOSSAdapter::BatchQueryPresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 176 · function

```
TOnlineAsyncOpHandle<FBatchQueryPresence> UE::Online::FPresenceOSSAdapter::BatchQueryPresence(FBatchQueryPresence::Params && Params)
```

AST · строки 176–230

```
178 Объявляет — TOnlineAsyncOpRef<FBatchQueryPresence> Op = GetOp<FBatchQueryPresence>(MoveTemp(Params));
180 Вызывает Op->Then([this](TOnlineAsyncOp<FBatchQueryPresence>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); Promise.EmplaceValue(); return Future; } TArray<FUniqueNetIdRef> NetIds; for (const FAccountId& TargetAccountId : Op.GetParams().TargetAccountIds) { const FUniqueNetIdPtr TargetUserNetId = Auth->GetUniqueNetId(TargetAccountId); if (!TargetUserNetId) { Op.SetError(Errors::InvalidParams()); Promise.EmplaceValue(); return Future; } NetIds.Add(TargetUserNetId.ToSharedRef()); } PresenceInt->QueryPresence(*LocalUserId, NetIds, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FBatchQueryPresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FBatchQueryPresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); })); return Future; }) .Enqueue(GetSerialQueue())
229 Возвращает Op->GetHandle()
```

<a id="sym-548893"></a>

## UE::Online::FPresenceOSSAdapter::BatchQueryPresence::__anon0564fd920302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 181 · function

```
UE::Online::FPresenceOSSAdapter::BatchQueryPresence::__anon0564fd920302(TOnlineAsyncOp<FBatchQueryPresence>& Op)
```

Лямбда AST · строки 181–226

```
180 Захват лямбды — [this]
182 Объявляет — TPromise<void> Promise;
183 Объявляет — TFuture<void> Future = Promise.GetFuture();
185 Объявляет — const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
186 Если (!LocalUserId)
188   Вызывает Op.SetError(Errors::InvalidUser())
189   Вызывает Promise.EmplaceValue()
190   Возвращает Future
193 Объявляет — TArray<FUniqueNetIdRef> NetIds;
194 Перебор — for (const FAccountId& TargetAccountId : Op.GetParams().TargetAccountIds)
196   Объявляет — const FUniqueNetIdPtr TargetUserNetId = Auth->GetUniqueNetId(TargetAccountId);
197   Если (!TargetUserNetId)
199     Вызывает Op.SetError(Errors::InvalidParams())
200     Вызывает Promise.EmplaceValue()
201     Возвращает Future
204   Вызывает NetIds.Add(TargetUserNetId.ToSharedRef())
207 Вызывает PresenceInt->QueryPresence(*LocalUserId, NetIds, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FBatchQueryPresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FBatchQueryPresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); }))
225 Возвращает Future
```

<a id="sym-548894"></a>

## UE::Online::FPresenceOSSAdapter::BatchQueryPresence::__anon0564fd920302::__anon0564fd920402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 208 · function

```
UE::Online::FPresenceOSSAdapter::BatchQueryPresence::__anon0564fd920302::__anon0564fd920402(const FUniqueNetId& UserId, const bool bWasSuccessful)
```

Лямбда AST · строки 208–223

```
207 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
209 Если (TOnlineAsyncOpPtr<FBatchQueryPresence> StrongOp = WeakOp.Pin())
211   Если (bWasSuccessful)
213     Объявляет — FBatchQueryPresence::Result Result;
214     Вызывает StrongOp->SetResult(MoveTemp(Result))
216   Иначе
218     Вызывает StrongOp->SetError(Errors::Unknown())
222 Вызывает Promise.EmplaceValue()
```

<a id="sym-548895"></a>

## UE::Online::FPresenceOSSAdapter::GetCachedPresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 232 · function

```
TOnlineResult<FGetCachedPresence> UE::Online::FPresenceOSSAdapter::GetCachedPresence(FGetCachedPresence::Params && Params)
```

AST · строки 232–246

```
234 Объявляет — const FUniqueNetId& User = *Auth->GetUniqueNetId(Params.LocalAccountId);
235 Объявляет — TSharedPtr<FOnlineUserPresence> Presence = MakeShared<FOnlineUserPresence>();
236 Объявляет — EOnlineCachedResult::Type Result = PresenceInt->GetCachedPresence(User, Presence);
237 Если (Result == EOnlineCachedResult::Success)
239   Объявляет — TSharedRef<FUserPresence> V2Presence = PresenceV1toV2(Params.TargetAccountId, *Presence);
240   Возвращает TOnlineResult<FGetCachedPresence>({V2Presence})
242 Иначе
244   Возвращает TOnlineResult<FGetCachedPresence>(Errors::NotFound())
```

<a id="sym-548896"></a>

## UE::Online::FPresenceOSSAdapter::UpdatePresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 248 · function

```
TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceOSSAdapter::UpdatePresence(FUpdatePresence::Params && Params)
```

AST · строки 248–281

```
250 Объявляет — TOnlineAsyncOpRef<FUpdatePresence> Op = GetOp<FUpdatePresence>(MoveTemp(Params));
252 Вызывает Op->Then([this](TOnlineAsyncOp<FUpdatePresence>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); TSharedRef<const FOnlineUserPresence> PresenceV1 = PresenceV2toV1(*Op.GetParams().Presence); PresenceInt->SetPresence(*Auth->GetUniqueNetId(Op.GetParams().LocalAccountId), PresenceV1->Status, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FUpdatePresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FUpdatePresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); })); return Future; }) .Enqueue(GetSerialQueue())
280 Возвращает Op->GetHandle()
```

<a id="sym-548897"></a>

## UE::Online::FPresenceOSSAdapter::UpdatePresence::__anon0564fd920502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 253 · function

```
UE::Online::FPresenceOSSAdapter::UpdatePresence::__anon0564fd920502(TOnlineAsyncOp<FUpdatePresence>& Op)
```

Лямбда AST · строки 253–277

```
252 Захват лямбды — [this]
254 Объявляет — TPromise<void> Promise;
255 Объявляет — TFuture<void> Future = Promise.GetFuture();
257 Объявляет — TSharedRef<const FOnlineUserPresence> PresenceV1 = PresenceV2toV1(*Op.GetParams().Presence);
258 Вызывает PresenceInt->SetPresence(*Auth->GetUniqueNetId(Op.GetParams().LocalAccountId), PresenceV1->Status, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FUpdatePresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FUpdatePresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); }))
276 Возвращает Future
```

<a id="sym-548898"></a>

## UE::Online::FPresenceOSSAdapter::UpdatePresence::__anon0564fd920502::__anon0564fd920602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 259 · function

```
UE::Online::FPresenceOSSAdapter::UpdatePresence::__anon0564fd920502::__anon0564fd920602(const FUniqueNetId& UserId, const bool bWasSuccessful)
```

Лямбда AST · строки 259–274

```
258 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
260 Если (TOnlineAsyncOpPtr<FUpdatePresence> StrongOp = WeakOp.Pin())
262   Если (bWasSuccessful)
264     Объявляет — FUpdatePresence::Result Result;
265     Вызывает StrongOp->SetResult(MoveTemp(Result))
267   Иначе
269     Вызывает StrongOp->SetError(Errors::Unknown())
273 Вызывает Promise.EmplaceValue()
```

<a id="sym-548899"></a>

## UE::Online::FPresenceOSSAdapter::PartialUpdatePresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 283 · function

```
TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceOSSAdapter::PartialUpdatePresence(FPartialUpdatePresence::Params && Params)
```

AST · строки 283–336

```
285 Объявляет — TOnlineAsyncOpRef<FPartialUpdatePresence> Op = GetOp<FPartialUpdatePresence>(MoveTemp(Params));
287 Вызывает Op->Then([this](TOnlineAsyncOp<FPartialUpdatePresence>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); const FPartialUpdatePresence::Params::FMutations& Mutations = Op.GetParams().Mutations; FOnlinePresenceSetPresenceParameters Parameters; if (Mutations.StatusString.IsSet()) { Parameters.StatusStr = Mutations.StatusString.GetValue(); } if (Mutations.Status.IsSet()) { Parameters.State = StatusV2toV1(Mutations.Status.GetValue()); } // todo: V1 doesnt have a clear path for doing key removals if (Mutations.UpdatedProperties.Num() > 0) { FOnlineKeyValuePairs<FPresenceKey, FVariantData> NewProperties; PropertiesV2toV1(Mutations.UpdatedProperties, NewProperties); Parameters.Properties = NewProperties; } PresenceInt->SetPresence(*Auth->GetUniqueNetId(Op.GetParams().LocalAccountId), MoveTemp(Parameters), *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FPartialUpdatePresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FPartialUpdatePresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); })); return Future; }) .Enqueue(GetSerialQueue())
335 Возвращает Op->GetHandle()
```

<a id="sym-548900"></a>

## UE::Online::FPresenceOSSAdapter::PartialUpdatePresence::__anon0564fd920702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 288 · function

```
UE::Online::FPresenceOSSAdapter::PartialUpdatePresence::__anon0564fd920702(TOnlineAsyncOp<FPartialUpdatePresence>& Op)
```

Лямбда AST · строки 288–332

```
287 Захват лямбды — [this]
289 Объявляет — TPromise<void> Promise;
290 Объявляет — TFuture<void> Future = Promise.GetFuture();
292 Объявляет — const FPartialUpdatePresence::Params::FMutations& Mutations = Op.GetParams().Mutations;
293 Объявляет — FOnlinePresenceSetPresenceParameters Parameters;
295 Если (Mutations.StatusString.IsSet())
297   Записывает в Parameters.StatusStr значение Mutations.StatusString.GetValue()
300 Если (Mutations.Status.IsSet())
302   Записывает в Parameters.State значение StatusV2toV1(Mutations.Status.GetValue())
306 Если (Mutations.UpdatedProperties.Num() > 0)
308   Объявляет — FOnlineKeyValuePairs<FPresenceKey, FVariantData> NewProperties;
309   Вызывает PropertiesV2toV1(Mutations.UpdatedProperties, NewProperties)
310   Записывает в Parameters.Properties значение NewProperties
313 Вызывает PresenceInt->SetPresence(*Auth->GetUniqueNetId(Op.GetParams().LocalAccountId), MoveTemp(Parameters), *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](const FUniqueNetId& UserId, const bool bWasSuccessful) mutable { if (TOnlineAsyncOpPtr<FPartialUpdatePresence> StrongOp = WeakOp.Pin()) { if (bWasSuccessful) { FPartialUpdatePresence::Result Result; StrongOp->SetResult(MoveTemp(Result)); } else { StrongOp->SetError(Errors::Unknown()); } } Promise.EmplaceValue(); }))
331 Возвращает Future
```

<a id="sym-548901"></a>

## UE::Online::FPresenceOSSAdapter::PartialUpdatePresence::__anon0564fd920702::__anon0564fd920802

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PresenceOSSAdapter.cpp, строка 314 · function

```
UE::Online::FPresenceOSSAdapter::PartialUpdatePresence::__anon0564fd920702::__anon0564fd920802(const FUniqueNetId& UserId, const bool bWasSuccessful)
```

Лямбда AST · строки 314–329

```
313 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
315 Если (TOnlineAsyncOpPtr<FPartialUpdatePresence> StrongOp = WeakOp.Pin())
317   Если (bWasSuccessful)
319     Объявляет — FPartialUpdatePresence::Result Result;
320     Вызывает StrongOp->SetResult(MoveTemp(Result))
322   Иначе
324     Вызывает StrongOp->SetError(Errors::Unknown())
328 Вызывает Promise.EmplaceValue()
```

<a id="sym-548902"></a>

## UE::Online::FPrivilegesOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PrivilegesOSSAdapter.cpp, строка 13 · function

```
void UE::Online::FPrivilegesOSSAdapter::PostInitialize()
```

Передаёт управление Super::PostInitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Super::PostInitialize()
```

<a id="sym-548903"></a>

## UE::Online::FPrivilegesOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PrivilegesOSSAdapter.cpp, строка 18 · function

```
void UE::Online::FPrivilegesOSSAdapter::PreShutdown()
```

Передаёт управление Super::PreShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Super::PreShutdown()
```

<a id="sym-548904"></a>

## UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PrivilegesOSSAdapter.cpp, строка 23 · function

```
TOnlineAsyncOpHandle<FQueryUserPrivilege> UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege(FQueryUserPrivilege::Params && Params)
```

AST · строки 23–74

```
25 Объявляет — TSharedRef<TOnlineAsyncOp<FQueryUserPrivilege>> Op = GetOp<FQueryUserPrivilege>(MoveTemp(Params));
27 Если (!Op->IsReady())
29   Объявляет — FAuthOSSAdapter* Auth = Services.Get<FAuthOSSAdapter>();
30   Объявляет — FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(Op->GetParams().LocalAccountId);
31   Если (!UniqueNetId.IsValid())
33     Вызывает Op->SetError(Errors::InvalidUser())
34     Возвращает Op->GetHandle()
37   Вызывает Op->Then([this, UniqueNetId](TOnlineAsyncOp<FQueryUserPrivilege>& Op) { TSharedPtr<TPromise<void>> Promise = MakeShared<TPromise<void>>(); ::EUserPrivileges::Type Privilege; switch (Op.GetParams().Privilege) { default: case EUserPrivileges::CanPlay: Privilege = ::EUserPrivileges::CanPlay; break; case EUserPrivileges::CanPlayOnline: Privilege = ::EUserPrivileges::CanPlayOnline; break; case EUserPrivileges::CanCommunicateViaTextOnline: Privilege = ::EUserPrivileges::CanCommunicateOnline; break; case EUserPrivileges::CanCommunicateViaVoiceOnline: Privilege = ::EUserPrivileges::CanCommunicateOnline; break; case EUserPrivileges::CanUseUserGeneratedContent: Privilege = ::EUserPrivileges::CanUseUserGeneratedContent; break; case EUserPrivileges::CanCrossPlay: Privilege = ::EUserPrivileges::CanUserCrossPlay; break; } GetIdentityInterface()->GetUserPrivilege(*UniqueNetId, Privilege, IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate::CreateLambda( [WeakOp = Op.AsWeak(), Promise](const FUniqueNetId& LocalUserId, ::EUserPrivileges::Type Privilege, uint32 PrivilegeResult) { TSharedPtr<TOnlineAsyncOp<FQueryUserPrivilege>> PinnedOp = WeakOp.Pin(); if (PinnedOp.IsValid()) { FQueryUserPrivilege::Result Result; // OSS EPrivilegeResults currently has the same values as OnlineServices EPrivilegeResults Result.PrivilegeResult = static_cast<EPrivilegeResults>(PrivilegeResult); PinnedOp->SetResult(MoveTemp(Result)); Promise->SetValue(); } }), EShowPrivilegeResolveUI::Default); return Promise->GetFuture(); }) .Enqueue(GetSerialQueue())
73 Возвращает Op->GetHandle()
```

<a id="sym-548905"></a>

## UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege::__anon1eebdb170102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PrivilegesOSSAdapter.cpp, строка 38 · function

```
UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege::__anon1eebdb170102(TOnlineAsyncOp<FQueryUserPrivilege>& Op)
```

Лямбда AST · строки 38–69

```
37 Захват лямбды — [this, UniqueNetId]
39 Объявляет — TSharedPtr<TPromise<void>> Promise = MakeShared<TPromise<void>>();
40 Объявляет — ::EUserPrivileges::Type Privilege;
41 Выбор ветви — switch (Op.GetParams().Privilege)
43   Ветка default
44   Ветка EUserPrivileges::CanPlay
44     Записывает в Privilege значение ::EUserPrivileges::CanPlay
44     Выходит из ближайшего цикла или switch — break;
45   Ветка EUserPrivileges::CanPlayOnline
45     Записывает в Privilege значение ::EUserPrivileges::CanPlayOnline
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EUserPrivileges::CanCommunicateViaTextOnline
46     Записывает в Privilege значение ::EUserPrivileges::CanCommunicateOnline
46     Выходит из ближайшего цикла или switch — break;
47   Ветка EUserPrivileges::CanCommunicateViaVoiceOnline
47     Записывает в Privilege значение ::EUserPrivileges::CanCommunicateOnline
47     Выходит из ближайшего цикла или switch — break;
48   Ветка EUserPrivileges::CanUseUserGeneratedContent
48     Записывает в Privilege значение ::EUserPrivileges::CanUseUserGeneratedContent
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EUserPrivileges::CanCrossPlay
49     Записывает в Privilege значение ::EUserPrivileges::CanUserCrossPlay
49     Выходит из ближайшего цикла или switch — break;
52 Вызывает GetIdentityInterface()->GetUserPrivilege(*UniqueNetId, Privilege, IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate::CreateLambda( [WeakOp = Op.AsWeak(), Promise](const FUniqueNetId& LocalUserId, ::EUserPrivileges::Type Privilege, uint32 PrivilegeResult) { TSharedPtr<TOnlineAsyncOp<FQueryUserPrivilege>> PinnedOp = WeakOp.Pin(); if (PinnedOp.IsValid()) { FQueryUserPrivilege::Result Result; // OSS EPrivilegeResults currently has the same values as OnlineServices EPrivilegeResults Result.PrivilegeResult = static_cast<EPrivilegeResults>(PrivilegeResult); PinnedOp->SetResult(MoveTemp(Result)); Promise->SetValue(); } }), EShowPrivilegeResolveUI::Default)
68 Возвращает Promise->GetFuture()
```

<a id="sym-548906"></a>

## UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege::__anon1eebdb170102::__anon1eebdb170202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PrivilegesOSSAdapter.cpp, строка 55 · function

```
UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege::__anon1eebdb170102::__anon1eebdb170202(const FUniqueNetId& LocalUserId, ::EUserPrivileges::Type Privilege, uint32 PrivilegeResult)
```

Лямбда AST · строки 55–66

```
54 Захват лямбды — [WeakOp = Op.AsWeak(), Promise]
56 Объявляет — TSharedPtr<TOnlineAsyncOp<FQueryUserPrivilege>> PinnedOp = WeakOp.Pin();
57 Если (PinnedOp.IsValid())
59   Объявляет — FQueryUserPrivilege::Result Result;
61   Записывает в Result.PrivilegeResult значение static_cast<EPrivilegeResults>(PrivilegeResult)
62   Вызывает PinnedOp->SetResult(MoveTemp(Result))
64   Вызывает Promise->SetValue()
```

<a id="sym-548907"></a>

## UE::Online::FPrivilegesOSSAdapter::GetIdentityInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/PrivilegesOSSAdapter.cpp, строка 76 · function

```
IOnlineIdentityPtr UE::Online::FPrivilegesOSSAdapter::GetIdentityInterface() const
```

AST · строки 76–79

```
78 Возвращает static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem().GetIdentityInterface()
```

<a id="sym-548908"></a>

## UE::Online::GetV1SessionSearchComparisonOp

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 23 · function

```
EOnlineComparisonOp::Type UE::Online::GetV1SessionSearchComparisonOp(const ESchemaAttributeComparisonOp & InValue)
```

AST · строки 23–39

```
25 Выбор ветви — switch (InValue)
27   Ветка ESchemaAttributeComparisonOp::Equals
27     Возвращает EOnlineComparisonOp::Equals
28   Ветка ESchemaAttributeComparisonOp::GreaterThan
28     Возвращает EOnlineComparisonOp::GreaterThan
29   Ветка ESchemaAttributeComparisonOp::GreaterThanEquals
29     Возвращает EOnlineComparisonOp::GreaterThanEquals
30   Ветка ESchemaAttributeComparisonOp::LessThan
30     Возвращает EOnlineComparisonOp::LessThan
31   Ветка ESchemaAttributeComparisonOp::LessThanEquals
31     Возвращает EOnlineComparisonOp::LessThanEquals
32   Ветка ESchemaAttributeComparisonOp::Near
32     Возвращает EOnlineComparisonOp::Near
33   Ветка ESchemaAttributeComparisonOp::NotEquals
33     Возвращает EOnlineComparisonOp::NotEquals
36 Вызывает checkNoEntry()
38 Возвращает EOnlineComparisonOp::Equals
```

<a id="sym-548909"></a>

## UE::Online::GetV2SessionVariant

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 41 · function

```
FSchemaVariant UE::Online::GetV2SessionVariant(const FVariantData & InValue)
```

AST · строки 41–113

```
43 Объявляет — FSchemaVariant Result;
45 Выбор ветви — switch(InValue.GetType())
47   Ветка EOnlineKeyValuePairDataType::Int32
49     Объявляет — int32 Value;
50     Вызывает InValue.GetValue(Value)
51     Вызывает Result.Set((int64)Value)
52     Выходит из ближайшего цикла или switch — break;
54   Ветка EOnlineKeyValuePairDataType::UInt32
56     Объявляет — uint32 Value;
57     Вызывает InValue.GetValue(Value)
58     Вызывает Result.Set((int64)Value)
59     Выходит из ближайшего цикла или switch — break;
61   Ветка EOnlineKeyValuePairDataType::Int64
63     Объявляет — int64 Value;
64     Вызывает InValue.GetValue(Value)
65     Вызывает Result.Set(Value)
66     Выходит из ближайшего цикла или switch — break;
68   Ветка EOnlineKeyValuePairDataType::UInt64
70     Объявляет — uint64 Value;
71     Вызывает InValue.GetValue(Value)
72     Вызывает Result.Set((int64)Value)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка EOnlineKeyValuePairDataType::Float
77     Объявляет — float Value;
78     Вызывает InValue.GetValue(Value)
79     Вызывает Result.Set((double)Value)
80     Выходит из ближайшего цикла или switch — break;
82   Ветка EOnlineKeyValuePairDataType::Double
84     Объявляет — double Value;
85     Вызывает InValue.GetValue(Value)
86     Вызывает Result.Set(Value)
87     Выходит из ближайшего цикла или switch — break;
89   Ветка EOnlineKeyValuePairDataType::String
91     Объявляет — FString Value;
92     Вызывает InValue.GetValue(Value)
93     Вызывает Result.Set(Value)
94     Выходит из ближайшего цикла или switch — break;
96   Ветка EOnlineKeyValuePairDataType::Bool
98     Объявляет — bool Value;
99     Вызывает InValue.GetValue(Value)
100     Вызывает Result.Set(Value)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка EOnlineKeyValuePairDataType::Empty
104   Ветка EOnlineKeyValuePairDataType::Blob
105   Ветка EOnlineKeyValuePairDataType::Json
106   Ветка EOnlineKeyValuePairDataType::MAX
107   Ветка default
108     Вызывает UE_LOGF(LogOnlineServices, Warning, "[GetV2SessionVariant] FVariantData type not supported by FSessionsVariant. No value was set.")
109     Выходит из ближайшего цикла или switch — break;
112 Возвращает Result
```

<a id="sym-548910"></a>

## UE::Online::GetV1VariantData

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 115 · function

```
FVariantData UE::Online::GetV1VariantData(const FSchemaVariant & InValue)
```

AST · строки 115–139

```
117 Объявляет — FVariantData Result;
119 Выбор ветви — switch (InValue.VariantType)
121   Ветка ESchemaAttributeType::Bool
122     Вызывает Result.SetValue(InValue.GetBoolean())
123     Выходит из ближайшего цикла или switch — break;
124   Ветка ESchemaAttributeType::Double
125     Вызывает Result.SetValue(InValue.GetDouble())
126     Выходит из ближайшего цикла или switch — break;
127   Ветка ESchemaAttributeType::Int64
128     Вызывает Result.SetValue(InValue.GetInt64())
129     Выходит из ближайшего цикла или switch — break;
130   Ветка ESchemaAttributeType::String
131     Вызывает Result.SetValue(InValue.GetString())
132     Выходит из ближайшего цикла или switch — break;
133   Ветка default
134     Вызывает UE_LOGF(LogOnlineServices, Warning, "[GetV1VariantData] FSchemaVariant type not supported by FVariantData. No value was set.")
135     Выходит из ближайшего цикла или switch — break;
138 Возвращает Result
```

<a id="sym-548911"></a>

## UE::Online::GetV2SessionsAttributeVisibility

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 141 · function

```
ESchemaAttributeVisibility UE::Online::GetV2SessionsAttributeVisibility(const EOnlineDataAdvertisementType::Type & InValue)
```

AST · строки 141–153

```
143 Выбор ветви — switch (InValue)
145   Ветка EOnlineDataAdvertisementType::DontAdvertise
146   Ветка EOnlineDataAdvertisementType::ViaPingOnly
146     Возвращает ESchemaAttributeVisibility::Private
147   Ветка EOnlineDataAdvertisementType::ViaOnlineService
148   Ветка EOnlineDataAdvertisementType::ViaOnlineServiceAndPing
148     Возвращает ESchemaAttributeVisibility::Public
151 Вызывает checkNoEntry()
152 Возвращает ESchemaAttributeVisibility::Private
```

<a id="sym-548912"></a>

## UE::Online::GetV1OnlineDataAdvertisementType

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 155 · function

```
EOnlineDataAdvertisementType::Type UE::Online::GetV1OnlineDataAdvertisementType(const ESchemaAttributeVisibility & InValue)
```

AST · строки 155–165

```
157 Выбор ветви — switch (InValue)
159   Ветка ESchemaAttributeVisibility::Private
159     Возвращает EOnlineDataAdvertisementType::DontAdvertise
160   Ветка ESchemaAttributeVisibility::Public
160     Возвращает EOnlineDataAdvertisementType::ViaOnlineServiceAndPing
163 Вызывает checkNoEntry()
164 Возвращает EOnlineDataAdvertisementType::DontAdvertise
```

<a id="sym-548913"></a>

## UE::Online::GetV2SessionSettings

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 167 · function

```
FCustomSessionSettingsMap UE::Online::GetV2SessionSettings(const::FSessionSettings & InSessionSettings)
```

AST · строки 167–182

```
169 Объявляет — FCustomSessionSettingsMap Result;
171 Перебор — for (const TPair<FName, FOnlineSessionSetting>& Entry : InSessionSettings)
173   Объявляет — FCustomSessionSetting NewCustomSetting;
174   Записывает в NewCustomSetting.Data значение GetV2SessionVariant(Entry.Value.Data)
175   Записывает в NewCustomSetting.Visibility значение GetV2SessionsAttributeVisibility(Entry.Value.AdvertisementType)
176   Записывает в NewCustomSetting.ID значение Entry.Value.ID
178   Вызывает Result.Emplace(Entry.Key, NewCustomSetting)
181 Возвращает Result
```

<a id="sym-548914"></a>

## UE::Online::GetV1SessionSettings

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 184 · function

```
::FSessionSettings UE::Online::GetV1SessionSettings(const FCustomSessionSettingsMap & InSessionSettings)
```

AST · строки 184–199

```
186 Объявляет — ::FSessionSettings Result;
188 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& Entry : InSessionSettings)
190   Объявляет — FOnlineSessionSetting NewSessionSetting;
191   Записывает в NewSessionSetting.Data значение GetV1VariantData(Entry.Value.Data)
192   Записывает в NewSessionSetting.AdvertisementType значение GetV1OnlineDataAdvertisementType(Entry.Value.Visibility)
193   Записывает в NewSessionSetting.ID значение Entry.Value.ID
195   Вызывает Result.Add(Entry.Key, NewSessionSetting)
198 Возвращает Result
```

<a id="sym-548915"></a>

## UE::Online::BuildV1SessionSearch

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 201 · function

```
TSharedRef<FOnlineSessionSearch> UE::Online::BuildV1SessionSearch(const FFindSessions::Params & SearchParams)
```

AST · строки 201–239

```
203 Объявляет — TSharedRef<FOnlineSessionSearch> Result = MakeShared<FOnlineSessionSearch>();
205 Записывает в Result->bIsLanQuery значение SearchParams.bFindLANSessions
207 Записывает в Result->MaxSearchResults значение SearchParams.MaxResults
209 Если (const FFindSessionsSearchFilter* PingBucketSize = Algo::FindBy(SearchParams.Filters, OSS_ADAPTER_SESSION_SEARCH_PING_BUCKET_SIZE, &FFindSessionsSearchFilter::Key))
211   Записывает в Result->PingBucketSize значение (int32)PingBucketSize->Value.GetInt64()
214 Если (const FFindSessionsSearchFilter* PlatformHash = Algo::FindBy(SearchParams.Filters, OSS_ADAPTER_SESSION_SEARCH_PLATFORM_HASH, &FFindSessionsSearchFilter::Key))
216   Записывает в Result->PlatformHash значение (int32)PlatformHash->Value.GetInt64()
219 Перебор — for (const FFindSessionsSearchFilter& SearchFilter : SearchParams.Filters)
221   Выбор ветви — switch (SearchFilter.Value.VariantType)
223     Ветка ESchemaAttributeType::Bool
224       Вызывает Result->QuerySettings.Set<bool>(SearchFilter.Key, SearchFilter.Value.GetBoolean(), GetV1SessionSearchComparisonOp(SearchFilter.ComparisonOp))
225       Выходит из ближайшего цикла или switch — break;
226     Ветка ESchemaAttributeType::Double
227       Вызывает Result->QuerySettings.Set<double>(SearchFilter.Key, SearchFilter.Value.GetDouble(), GetV1SessionSearchComparisonOp(SearchFilter.ComparisonOp))
228       Выходит из ближайшего цикла или switch — break;
229     Ветка ESchemaAttributeType::Int64
230       Вызывает Result->QuerySettings.Set<uint64>(SearchFilter.Key, (uint64)SearchFilter.Value.GetInt64(), GetV1SessionSearchComparisonOp(SearchFilter.ComparisonOp))
231       Выходит из ближайшего цикла или switch — break;
232     Ветка ESchemaAttributeType::String
233       Вызывает Result->QuerySettings.Set<FString>(SearchFilter.Key, SearchFilter.Value.GetString(), GetV1SessionSearchComparisonOp(SearchFilter.ComparisonOp))
234       Выходит из ближайшего цикла или switch — break;
238 Возвращает Result
```

<a id="sym-548916"></a>

## UE::Online::WriteV2SessionInfoFromV1Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 243 · function

```
void UE::Online::WriteV2SessionInfoFromV1Session(const FOnlineSession & InSession,FSessionInfo & OutInfo)
```

AST · строки 243–255

```
245 Записывает в OutInfo.SessionIdOverride значение InSession.SessionSettings.SessionIdOverride
246 Объявляет — bool bAllowSanctionedPlayers = false;
247 Вызывает InSession.SessionSettings.Get(OSS_ADAPTER_SESSIONS_ALLOW_SANCTIONED_PLAYERS, bAllowSanctionedPlayers)
248 Записывает в OutInfo.bAllowSanctionedPlayers значение bAllowSanctionedPlayers
250 Записывает в OutInfo.bAntiCheatProtected значение InSession.SessionSettings.bAntiCheatProtected
252 Записывает в OutInfo.bIsDedicatedServerSession значение InSession.SessionSettings.bIsDedicated
254 Записывает в OutInfo.bIsLANSession значение InSession.SessionSettings.bIsLANMatch
```

<a id="sym-548917"></a>

## UE::Online::FSessionOSSAdapter::FSessionOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 257 · function

```
UE::Online::FSessionOSSAdapter::FSessionOSSAdapter(const FOnlineSession & InSession,const FOnlineSessionId & InSessionId)
```

AST · строки 257–262

```
258 Инициализирует — : V1Session(InSession)
260 Вызывает WriteV2SessionInfoFromV1Session(InSession, SessionInfo)
261 Записывает в SessionInfo.SessionId значение InSessionId
```

<a id="sym-548918"></a>

## UE::Online::FSessionOSSAdapter::Cast

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 264 · function

```
const FSessionOSSAdapter & UE::Online::FSessionOSSAdapter::Cast(const ISession & InSession)
```

Границы Ctags · строки 264–269

```
268 Возвращает static_cast<const FSessionOSSAdapter&>(InSession)
```

<a id="sym-548919"></a>

## UE::Online::FSessionOSSAdapter::GetV1Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 271 · function

```
const FOnlineSession & UE::Online::FSessionOSSAdapter::GetV1Session() const
```

Границы Ctags · строки 271–274

```
273 Возвращает V1Session
```

<a id="sym-548920"></a>

## UE::Online::FSessionOSSAdapter::DumpState

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 276 · function

```
void UE::Online::FSessionOSSAdapter::DumpState() const
```

AST · строки 276–280

```
278 Вызывает FSessionCommon::DumpState()
279 Вызывает UE_LOGF(LogOnlineServices, Log, "V1Session: SessionId [%ls]", *V1Session.GetSessionIdStr())
```

<a id="sym-548921"></a>

## UE::Online::FSessionsOSSAdapter::FSessionsOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 284 · function

```
UE::Online::FSessionsOSSAdapter::FSessionsOSSAdapter(FOnlineServicesOSSAdapter & InServices)
```

AST · строки 284–287

```
285 Инициализирует — : Super(InServices)
286 Пустое тело функции.
```

<a id="sym-548922"></a>

## UE::Online::FSessionsOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 289 · function

```
void UE::Online::FSessionsOSSAdapter::Initialize()
```

AST · строки 289–392

```
291 Вызывает Super::Initialize()
293 Объявляет — IOnlineSubsystem& SubsystemV1 = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem();
295 Записывает в SessionsInterface значение SubsystemV1.GetSessionInterface()
296 Вызывает check(SessionsInterface)
298 Записывает в IdentityInterface значение SubsystemV1.GetIdentityInterface()
299 Вызывает check(IdentityInterface)
303 Вызывает SessionsInterface->AddOnSessionUserInviteAcceptedDelegate_Handle(FOnSessionUserInviteAcceptedDelegate::CreateLambda([this](const bool bWasSuccessful, const int32 ControllerId, FUniqueNetIdPtr InvitedUserIdPtr, const FOnlineSessionSearchResult& InviteResult) { FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services); FUniqueNetIdRef LocalAccountId = FUniqueNetIdString::EmptyId(); FUniqueNetIdPtr LocalAccountIdPtr = IdentityInterface->GetUniquePlayerId(ControllerId); if (LocalAccountIdPtr.IsValid()) { LocalAccountId = (*LocalAccountIdPtr).AsShared(); } TSharedRef<FSessionCommon> V2Session = BuildV2Session(&InviteResult.Session); const FAccountId LocalAccountIdV2 = ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(LocalAccountId); AddSearchResult(V2Session, LocalAccountIdV2); FUISessionJoinRequested Event { LocalAccountIdV2, TResult<FOnlineSessionId, FOnlineError>(GetSessionIdRegistry().FindOrAddHandle(InviteResult.Session.SessionInfo->GetSessionId().AsShared())), EUISessionJoinRequestedSource::FromInvitation }; SessionEvents.OnUISessionJoinRequested.Broadcast(Event); }))
327 Вызывает SessionsInterface->AddOnCreateSessionCompleteDelegate_Handle(FOnCreateSessionCompleteDelegate::CreateLambda([this](FName SessionName, bool bSessionCompletionResult) { if (bSessionCompletionResult) { FAccountId AccountId; FOnlineSessionId OnlineSessionId; if (GetAccountIdAndSessionIdFromNamedSession(SessionName, AccountId, OnlineSessionId)) { const FSessionCreated Event { AccountId, OnlineSessionId }; SessionEvents.OnSessionCreated.Broadcast(Event); } } }))
341 Вызывает SessionsInterface->AddOnJoinSessionCompleteDelegate_Handle(FOnJoinSessionCompleteDelegate::CreateLambda([this](FName SessionName, EOnJoinSessionCompleteResult::Type JoinSessionType) { if (JoinSessionType == EOnJoinSessionCompleteResult::Type::Success) { FAccountId AccountId; FOnlineSessionId OnlineSessionId; if (GetAccountIdAndSessionIdFromNamedSession(SessionName, AccountId, OnlineSessionId)) { const FSessionJoined Event { AccountId, OnlineSessionId }; SessionEvents.OnSessionJoined.Broadcast(Event); } } }))
355 Вызывает SessionsInterface->AddOnSessionParticipantJoinedDelegate_Handle(FOnSessionParticipantJoinedDelegate::CreateLambda([this](FName SessionName, const FUniqueNetId& TargetUniqueNetId) { // We won't update a session that can't be retrieved from the OSS or doesn't exist in OnlineServices anymore if (UpdateV2Session(SessionName)) { const FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services); const FUniqueNetIdRef TargetUniqueNetIdRef = TargetUniqueNetId.AsShared(); const FAccountId TargetAccountId = ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(TargetUniqueNetIdRef); FSessionUpdate SessionUpdate; SessionUpdate.AddedSessionMembers.Emplace(TargetAccountId); const FSessionUpdated Event{ SessionName , SessionUpdate }; SessionEvents.OnSessionUpdated.Broadcast(Event); } }))
373 Вызывает SessionsInterface->AddOnSessionParticipantLeftDelegate_Handle(FOnSessionParticipantLeftDelegate::CreateLambda([this](FName SessionName, const FUniqueNetId& TargetUniqueNetId, EOnSessionParticipantLeftReason LeaveReason) { // We won't update a session that can't be retrieved from the OSS or doesn't exist in OnlineServices anymore if (UpdateV2Session(SessionName)) { const FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services); const FUniqueNetIdRef TargetUniqueNetIdRef = TargetUniqueNetId.AsShared(); const FAccountId TargetAccountId = ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(TargetUniqueNetIdRef); FSessionUpdate SessionUpdate; SessionUpdate.RemovedSessionMembers.Emplace(TargetAccountId); const FSessionUpdated Event{ SessionName , SessionUpdate }; SessionEvents.OnSessionUpdated.Broadcast(Event); } }))
```

<a id="sym-548923"></a>

## UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 304 · function

```
UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40102(const bool bWasSuccessful, const int32 ControllerId, FUniqueNetIdPtr InvitedUserIdPtr, const FOnlineSessionSearchResult& InviteResult)
```

Лямбда AST · строки 304–325

```
303 Захват лямбды — [this]
305 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
307 Объявляет — FUniqueNetIdRef LocalAccountId = FUniqueNetIdString::EmptyId();
308 Объявляет — FUniqueNetIdPtr LocalAccountIdPtr = IdentityInterface->GetUniquePlayerId(ControllerId);
309 Если (LocalAccountIdPtr.IsValid())
311   Записывает в LocalAccountId значение (*LocalAccountIdPtr).AsShared()
314 Объявляет — TSharedRef<FSessionCommon> V2Session = BuildV2Session(&InviteResult.Session);
315 Объявляет — const FAccountId LocalAccountIdV2 = ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(LocalAccountId);
316 Вызывает AddSearchResult(V2Session, LocalAccountIdV2)
318 Объявляет — FUISessionJoinRequested Event { LocalAccountIdV2, TResult<FOnlineSessionId, FOnlineError>(GetSessionIdRegistry().FindOrAddHandle(InviteResult.Session.SessionInfo->GetSessionId().AsShared())), EUISessionJoinRequestedSource::FromInvitation };
324 Вызывает SessionEvents.OnUISessionJoinRequested.Broadcast(Event)
```

<a id="sym-548924"></a>

## UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 328 · function

```
UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40202(FName SessionName, bool bSessionCompletionResult)
```

Лямбда AST · строки 328–339

```
327 Захват лямбды — [this]
329 Если (bSessionCompletionResult)
331   Объявляет — FAccountId AccountId;
332   Объявляет — FOnlineSessionId OnlineSessionId;
333   Если (GetAccountIdAndSessionIdFromNamedSession(SessionName, AccountId, OnlineSessionId))
335     Объявляет — const FSessionCreated Event { AccountId, OnlineSessionId };
336     Вызывает SessionEvents.OnSessionCreated.Broadcast(Event)
```

<a id="sym-548925"></a>

## UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 342 · function

```
UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40302(FName SessionName, EOnJoinSessionCompleteResult::Type JoinSessionType)
```

Лямбда AST · строки 342–353

```
341 Захват лямбды — [this]
343 Если (JoinSessionType == EOnJoinSessionCompleteResult::Type::Success)
345   Объявляет — FAccountId AccountId;
346   Объявляет — FOnlineSessionId OnlineSessionId;
347   Если (GetAccountIdAndSessionIdFromNamedSession(SessionName, AccountId, OnlineSessionId))
349     Объявляет — const FSessionJoined Event { AccountId, OnlineSessionId };
350     Вызывает SessionEvents.OnSessionJoined.Broadcast(Event)
```

<a id="sym-548926"></a>

## UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 356 · function

```
UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40402(FName SessionName, const FUniqueNetId& TargetUniqueNetId)
```

Лямбда AST · строки 356–371

```
355 Захват лямбды — [this]
358 Если (UpdateV2Session(SessionName))
360   Объявляет — const FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
361   Объявляет — const FUniqueNetIdRef TargetUniqueNetIdRef = TargetUniqueNetId.AsShared();
362   Объявляет — const FAccountId TargetAccountId = ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(TargetUniqueNetIdRef);
364   Объявляет — FSessionUpdate SessionUpdate;
365   Вызывает SessionUpdate.AddedSessionMembers.Emplace(TargetAccountId)
367   Объявляет — const FSessionUpdated Event{ SessionName , SessionUpdate };
369   Вызывает SessionEvents.OnSessionUpdated.Broadcast(Event)
```

<a id="sym-548927"></a>

## UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 374 · function

```
UE::Online::FSessionsOSSAdapter::Initialize::__anon2948b9f40502(FName SessionName, const FUniqueNetId& TargetUniqueNetId, EOnSessionParticipantLeftReason LeaveReason)
```

Лямбда AST · строки 374–389

```
373 Захват лямбды — [this]
376 Если (UpdateV2Session(SessionName))
378   Объявляет — const FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
379   Объявляет — const FUniqueNetIdRef TargetUniqueNetIdRef = TargetUniqueNetId.AsShared();
380   Объявляет — const FAccountId TargetAccountId = ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(TargetUniqueNetIdRef);
382   Объявляет — FSessionUpdate SessionUpdate;
383   Вызывает SessionUpdate.RemovedSessionMembers.Emplace(TargetAccountId)
385   Объявляет — const FSessionUpdated Event{ SessionName , SessionUpdate };
387   Вызывает SessionEvents.OnSessionUpdated.Broadcast(Event)
```

<a id="sym-548928"></a>

## UE::Online::FSessionsOSSAdapter::Shutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 394 · function

```
void UE::Online::FSessionsOSSAdapter::Shutdown()
```

AST · строки 394–405

```
396 Вызывает SessionsInterface->ClearOnSessionInviteReceivedDelegates(this)
397 Вызывает SessionsInterface->ClearOnSessionUserInviteAcceptedDelegates(this)
398 Вызывает SessionsInterface->ClearOnSessionParticipantJoinedDelegates(this)
399 Вызывает SessionsInterface->ClearOnSessionParticipantLeftDelegates(this)
400 Вызывает SessionsInterface->ClearOnSessionParticipantSettingsUpdatedDelegates(this)
401 Вызывает SessionsInterface->ClearOnCreateSessionCompleteDelegates(this)
402 Вызывает SessionsInterface->ClearOnJoinSessionCompleteDelegates(this)
404 Вызывает Super::Shutdown()
```

<a id="sym-548929"></a>

## UE::Online::FSessionsOSSAdapter::CreateSessionImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 407 · function

```
TFuture<TOnlineResult<FCreateSession>> UE::Online::FSessionsOSSAdapter::CreateSessionImpl(const FCreateSession::Params & Params)
```

AST · строки 407–437

```
410 Объявляет — TPromise<TOnlineResult<FCreateSession>> Promise;
411 Объявляет — TFuture<TOnlineResult<FCreateSession>> Future = Promise.GetFuture();
414 Объявляет — const FUniqueNetIdRef LocalAccountId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId).ToSharedRef();
416 Вызывает MakeMulticastAdapter(this, SessionsInterface->OnCreateSessionCompleteDelegates, [this, Promise = MoveTemp(Promise), Params](FName SessionName, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { Promise.EmplaceValue(Errors::RequestFailure()); return; } const FNamedOnlineSession* V1Session = SessionsInterface->GetNamedSession(SessionName); TSharedRef<FSessionCommon> V2Session = BuildV2Session(V1Session); AddSessionWithReferences(V2Session, Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled); Promise.EmplaceValue(FCreateSession::Result{ }); })
434 Вызывает SessionsInterface->CreateSession(*LocalAccountId, Params.SessionName, BuildV1SettingsForCreate(Params))
436 Возвращает Future
```

<a id="sym-548930"></a>

## UE::Online::FSessionsOSSAdapter::CreateSessionImpl::__anon2948b9f40602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 418 · function

```
UE::Online::FSessionsOSSAdapter::CreateSessionImpl::__anon2948b9f40602(FName SessionName, const bool bWasSuccessful)
```

Лямбда AST · строки 418–432

```
417 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
419 Если (!bWasSuccessful)
421   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
422   Завершает вызов без значения
425 Объявляет — const FNamedOnlineSession* V1Session = SessionsInterface->GetNamedSession(SessionName);
427 Объявляет — TSharedRef<FSessionCommon> V2Session = BuildV2Session(V1Session);
429 Вызывает AddSessionWithReferences(V2Session, Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled)
431 Вызывает Promise.EmplaceValue(FCreateSession::Result{ })
```

<a id="sym-548931"></a>

## UE::Online::FSessionsOSSAdapter::UpdateSessionSettingsImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 439 · function

```
TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsOSSAdapter::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

AST · строки 439–491

```
441 Объявляет — TPromise<TOnlineResult<FUpdateSessionSettings>> Promise;
442 Объявляет — TFuture<TOnlineResult<FUpdateSessionSettings>> Future = Promise.GetFuture();
444 Вызывает MakeMulticastAdapter(this, SessionsInterface->OnUpdateSessionCompleteDelegates, [this, Promise = MoveTemp(Promise), OpParams = Params](FName SessionName, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { Promise.EmplaceValue(Errors::RequestFailure()); return; } TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ SessionName }); if (GetMutableSessionByNameResult.IsOk()) { // We update our local session TSharedRef<FSessionCommon>& FoundSession = GetMutableSessionByNameResult.GetOkValue().Session; FSessionUpdate SessionUpdateData = BuildSessionUpdate(FoundSession, OpParams.Mutations); (*FoundSession) += SessionUpdateData; // We set the result and fire the event Promise.EmplaceValue(FUpdateSessionSettings::Result{ }); FSessionUpdated SessionUpdatedEvent{ OpParams.SessionName, SessionUpdateData }; SessionEvents.OnSessionUpdated.Broadcast(SessionUpdatedEvent); } else { Promise.EmplaceValue(Errors::NotFound()); } })
475 Объявляет — const TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ Params.SessionName });
476 Вызывает check(GetMutableSessionByNameResult.IsOk())
478 Объявляет — const TSharedRef<FSessionCommon>& FoundSession = GetMutableSessionByNameResult.GetOkValue().Session;
481 Объявляет — FSessionSettings UpdatedV2Settings = FoundSession->SessionSettings;
482 Объявляет — FSessionUpdate SessionUpdate = BuildSessionUpdate(FoundSession, Params.Mutations);
483 Вызывает check(SessionUpdate.SessionSettingsChanges.IsSet())
484 Обновляет UpdatedV2Settings операцией += с SessionUpdate.SessionSettingsChanges.GetValue()
486 Объявляет — FOnlineSessionSettings UpdatedV1Settings = BuildV1SettingsForUpdate(Params.LocalAccountId, FoundSession, UpdatedV2Settings);
488 Вызывает SessionsInterface->UpdateSession(Params.SessionName, UpdatedV1Settings)
490 Возвращает Future
```

<a id="sym-548932"></a>

## UE::Online::FSessionsOSSAdapter::UpdateSessionSettingsImpl::__anon2948b9f40702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 446 · function

```
UE::Online::FSessionsOSSAdapter::UpdateSessionSettingsImpl::__anon2948b9f40702(FName SessionName, const bool bWasSuccessful)
```

Лямбда AST · строки 446–473

```
445 Захват лямбды — [this, Promise = MoveTemp(Promise), OpParams = Params]
447 Если (!bWasSuccessful)
449   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
450   Завершает вызов без значения
453 Объявляет — TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ SessionName });
454 Если (GetMutableSessionByNameResult.IsOk())
457   Объявляет — TSharedRef<FSessionCommon>& FoundSession = GetMutableSessionByNameResult.GetOkValue().Session;
459   Объявляет — FSessionUpdate SessionUpdateData = BuildSessionUpdate(FoundSession, OpParams.Mutations);
461   Обновляет (*FoundSession) операцией += с SessionUpdateData
464   Вызывает Promise.EmplaceValue(FUpdateSessionSettings::Result{ })
466   Объявляет — FSessionUpdated SessionUpdatedEvent{ OpParams.SessionName, SessionUpdateData };
467   Вызывает SessionEvents.OnSessionUpdated.Broadcast(SessionUpdatedEvent)
469 Иначе
471   Вызывает Promise.EmplaceValue(Errors::NotFound())
```

<a id="sym-548933"></a>

## UE::Online::FSessionsOSSAdapter::LeaveSessionImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 493 · function

```
TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsOSSAdapter::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

AST · строки 493–531

```
495 Объявляет — TPromise<TOnlineResult<FLeaveSession>> Promise;
496 Объявляет — TFuture<TOnlineResult<FLeaveSession>> Future = Promise.GetFuture();
498 Вызывает MakeMulticastAdapter(this, SessionsInterface->OnDestroySessionCompleteDelegates, [this, Promise = MoveTemp(Promise), Params](FName SessionName, const bool bWasSuccessful) mutable { if (!bWasSuccessful) { Promise.EmplaceValue(Errors::RequestFailure()); SessionsInterface->ClearOnDestroySessionCompleteDelegates(this); return; } TOnlineResult<FGetSessionByName> GetSessionByNameResult = GetSessionByName({ Params.SessionName }); if (GetSessionByNameResult.IsOk()) { TSharedRef<const ISession> FoundSession = GetSessionByNameResult.GetOkValue().Session; ClearSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId); Promise.EmplaceValue(FLeaveSession::Result{ }); FSessionLeft SessionLeftEvent; SessionLeftEvent.LocalAccountId = Params.LocalAccountId; SessionEvents.OnSessionLeft.Broadcast(SessionLeftEvent); } else { Promise.EmplaceValue(GetSessionByNameResult.GetErrorValue()); } })
528 Вызывает SessionsInterface->DestroySession(Params.SessionName)
530 Возвращает Future
```

<a id="sym-548934"></a>

## UE::Online::FSessionsOSSAdapter::LeaveSessionImpl::__anon2948b9f40802

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 500 · function

```
UE::Online::FSessionsOSSAdapter::LeaveSessionImpl::__anon2948b9f40802(FName SessionName, const bool bWasSuccessful)
```

Лямбда AST · строки 500–526

```
499 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
501 Если (!bWasSuccessful)
503   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
504   Вызывает SessionsInterface->ClearOnDestroySessionCompleteDelegates(this)
505   Завершает вызов без значения
508 Объявляет — TOnlineResult<FGetSessionByName> GetSessionByNameResult = GetSessionByName({ Params.SessionName });
509 Если (GetSessionByNameResult.IsOk())
511   Объявляет — TSharedRef<const ISession> FoundSession = GetSessionByNameResult.GetOkValue().Session;
513   Вызывает ClearSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId)
515   Вызывает Promise.EmplaceValue(FLeaveSession::Result{ })
517   Объявляет — FSessionLeft SessionLeftEvent;
518   Записывает в SessionLeftEvent.LocalAccountId значение Params.LocalAccountId
520   Вызывает SessionEvents.OnSessionLeft.Broadcast(SessionLeftEvent)
522 Иначе
524   Вызывает Promise.EmplaceValue(GetSessionByNameResult.GetErrorValue())
```

<a id="sym-548935"></a>

## UE::Online::FSessionsOSSAdapter::FindSessionsImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 533 · function

```
TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsOSSAdapter::FindSessionsImpl(const FFindSessions::Params & Params)
```

AST · строки 533–684

```
535 Объявляет — TPromise<TOnlineResult<FFindSessions>> Promise;
536 Объявляет — TFuture<TOnlineResult<FFindSessions>> Future = Promise.GetFuture();
539 Вызывает SearchResultsUserMap.FindOrAdd(Params.LocalAccountId).Reset()
540 Вызывает CurrentSessionSearchPromisesUserMap.Emplace(Params.LocalAccountId, MoveTemp(Promise))
542 Объявляет — const FUniqueNetIdPtr LocalAccountIdPtr = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
543 Вызывает check(LocalAccountIdPtr.IsValid())
544 Объявляет — const FUniqueNetIdRef LocalAccountId = LocalAccountIdPtr.ToSharedRef();
546 Если (Params.SessionId.IsSet())
548   Если (const FUniqueNetIdPtr SessionIdPtr = GetSessionIdRegistry().GetIdValue(*Params.SessionId))
550     Объявляет — const FUniqueNetIdRef SessionIdRef = SessionIdPtr.ToSharedRef();
552     Вызывает MakeMulticastAdapter(this, SessionsInterface->OnFindSessionsCompleteDelegates, [this, Params](bool bWasSuccessful) { TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId); if (bWasSuccessful) { TSharedRef<FOnlineSessionSearch>& PendingV1SessionSearch = PendingV1SessionSearchesPerUser.FindChecked(Params.LocalAccountId); TArray<TSharedRef<FSessionCommon>> FoundSessions = BuildV2SessionSearchResults(PendingV1SessionSearch->SearchResults); for (const TSharedRef<FSessionCommon>& FoundSession : FoundSessions) { AddSearchResult(FoundSession, Params.LocalAccountId); } TArray<FOnlineSessionId> SearchResults = SearchResultsUserMap.FindOrAdd(Params.LocalAccountId); Promise.EmplaceValue(FFindSessions::Result{ SearchResults }); } else { Promise.EmplaceValue(Errors::RequestFailure()); } CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); PendingV1SessionSearchesPerUser.Remove(Params.LocalAccountId); })
579     Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
581     Объявляет — FUniqueNetIdRef TargetIdRef = FUniqueNetIdString::EmptyId();
582     Если (Params.TargetUser.IsSet())
584       Записывает в TargetIdRef значение ServicesOSSAdapter.GetAccountIdRegistry().GetIdValue(*Params.TargetUser).ToSharedRef()
587     Вызывает PendingV1SessionSearchesPerUser.Emplace(Params.LocalAccountId, MakeShared<FOnlineSessionSearch>())
589     Вызывает SessionsInterface->FindSessionById(*LocalAccountId, *SessionIdRef, *TargetIdRef, *MakeDelegateAdapter(this, [this, Params](int32 LocalUserNum, bool bWasSuccessful, const FOnlineSessionSearchResult& SingleSearchResult) mutable { TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId); if (!bWasSuccessful) { Promise.EmplaceValue(Errors::RequestFailure()); return; } TSharedRef<FOnlineSessionSearch>& PendingV1SessionSearch = PendingV1SessionSearchesPerUser.FindChecked(Params.LocalAccountId); PendingV1SessionSearch->SearchResults.Add(SingleSearchResult); }))
604   Иначе
606     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSessionsOSSAdapter::FindSessionsImpl] UniqueNetId could not be found for SessionId %ls", *ToLogString(*Params.SessionId))
607     Вызывает Promise.EmplaceValue(Errors::InvalidParams())
608     Возвращает Future
611 Иначе
611   Если (Params.TargetUser.IsSet())
613     Объявляет — int32 LocalUserNum = Services.Get<FAuthOSSAdapter>()->GetLocalUserNum(Params.LocalAccountId);
615     Вызывает MakeMulticastAdapter(this, SessionsInterface->OnFindFriendSessionCompleteDelegates[LocalUserNum], [this, Params](int32 LocalAccountId, bool bWasSuccessful, const TArray<FOnlineSessionSearchResult>& FriendSearchResults) { TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId); if (bWasSuccessful) { TArray<TSharedRef<FSessionCommon>> FoundSessions = BuildV2SessionSearchResults(FriendSearchResults); for (const TSharedRef<FSessionCommon>& FoundSession : FoundSessions) { AddSearchResult(FoundSession,Params.LocalAccountId); } TArray<FOnlineSessionId> SearchResults = SearchResultsUserMap.FindOrAdd(Params.LocalAccountId); Promise.EmplaceValue(FFindSessions::Result{ SearchResults }); } else { Promise.EmplaceValue(Errors::RequestFailure()); } CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); PendingV1SessionSearchesPerUser.Remove(Params.LocalAccountId); })
640     Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
642     Объявляет — TArray<FUniqueNetIdRef> TargetUniqueNetIds = { ServicesOSSAdapter.GetAccountIdRegistry().GetIdValue(*Params.TargetUser).ToSharedRef() };
645     Вызывает PendingV1SessionSearchesPerUser.Emplace(Params.LocalAccountId, MakeShared<FOnlineSessionSearch>())
647     Вызывает SessionsInterface->FindFriendSession(*LocalAccountId, TargetUniqueNetIds)
649   Иначе
651     Вызывает MakeMulticastAdapter(this, SessionsInterface->OnFindSessionsCompleteDelegates, [this, Params](bool bWasSuccessful) mutable { TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId); if (bWasSuccessful) { TSharedRef<FOnlineSessionSearch>& PendingV1SessionSearch = PendingV1SessionSearchesPerUser.FindChecked(Params.LocalAccountId); TArray<TSharedRef<FSessionCommon>> FoundSessions = BuildV2SessionSearchResults(PendingV1SessionSearch->SearchResults); for (const TSharedRef<FSessionCommon>& FoundSession : FoundSessions) { AddSearchResult(FoundSession, Params.LocalAccountId); } TArray<FOnlineSessionId> SearchResults = SearchResultsUserMap.FindOrAdd(Params.LocalAccountId); Promise.EmplaceValue(FFindSessions::Result{ SearchResults }); } else { Promise.EmplaceValue(Errors::RequestFailure()); } CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId); PendingV1SessionSearchesPerUser.Remove(Params.LocalAccountId); })
678     Объявляет — TSharedRef<FOnlineSessionSearch>& PendingV1SessionSearch = PendingV1SessionSearchesPerUser.Emplace(Params.LocalAccountId, BuildV1SessionSearch(Params));
680     Вызывает SessionsInterface->FindSessions(*LocalAccountId, PendingV1SessionSearch)
683 Возвращает Future
```

<a id="sym-548936"></a>

## UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40902

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 554 · function

```
UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40902(bool bWasSuccessful)
```

Лямбда AST · строки 554–577

```
553 Захват лямбды — [this, Params]
555 Объявляет — TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId);
557 Если (bWasSuccessful)
559   Объявляет — TSharedRef<FOnlineSessionSearch>& PendingV1SessionSearch = PendingV1SessionSearchesPerUser.FindChecked(Params.LocalAccountId);
561   Объявляет — TArray<TSharedRef<FSessionCommon>> FoundSessions = BuildV2SessionSearchResults(PendingV1SessionSearch->SearchResults);
562   Перебор — for (const TSharedRef<FSessionCommon>& FoundSession : FoundSessions)
564     Вызывает AddSearchResult(FoundSession, Params.LocalAccountId)
567   Объявляет — TArray<FOnlineSessionId> SearchResults = SearchResultsUserMap.FindOrAdd(Params.LocalAccountId);
568   Вызывает Promise.EmplaceValue(FFindSessions::Result{ SearchResults })
570 Иначе
572   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
575 Вызывает CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId)
576 Вызывает PendingV1SessionSearchesPerUser.Remove(Params.LocalAccountId)
```

<a id="sym-548937"></a>

## UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40a02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 590 · function

```
UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40a02(int32 LocalUserNum, bool bWasSuccessful, const FOnlineSessionSearchResult& SingleSearchResult)
```

Лямбда AST · строки 590–602

```
589 Захват лямбды — [this, Params]
591 Объявляет — TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId);
593 Если (!bWasSuccessful)
595   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
596   Завершает вызов без значения
599 Объявляет — TSharedRef<FOnlineSessionSearch>& PendingV1SessionSearch = PendingV1SessionSearchesPerUser.FindChecked(Params.LocalAccountId);
601 Вызывает PendingV1SessionSearch->SearchResults.Add(SingleSearchResult)
```

<a id="sym-548938"></a>

## UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40b02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 617 · function

```
UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40b02(int32 LocalAccountId, bool bWasSuccessful, const TArray<FOnlineSessionSearchResult>& FriendSearchResults)
```

Лямбда AST · строки 617–638

```
616 Захват лямбды — [this, Params]
618 Объявляет — TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId);
620 Если (bWasSuccessful)
622   Объявляет — TArray<TSharedRef<FSessionCommon>> FoundSessions = BuildV2SessionSearchResults(FriendSearchResults);
623   Перебор — for (const TSharedRef<FSessionCommon>& FoundSession : FoundSessions)
625     Вызывает AddSearchResult(FoundSession,Params.LocalAccountId)
628   Объявляет — TArray<FOnlineSessionId> SearchResults = SearchResultsUserMap.FindOrAdd(Params.LocalAccountId);
629   Вызывает Promise.EmplaceValue(FFindSessions::Result{ SearchResults })
631 Иначе
633   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
636 Вызывает CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId)
637 Вызывает PendingV1SessionSearchesPerUser.Remove(Params.LocalAccountId)
```

<a id="sym-548939"></a>

## UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40c02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 653 · function

```
UE::Online::FSessionsOSSAdapter::FindSessionsImpl::__anon2948b9f40c02(bool bWasSuccessful)
```

Лямбда AST · строки 653–676

```
652 Захват лямбды — [this, Params]
654 Объявляет — TPromise<TOnlineResult<FFindSessions>>& Promise = CurrentSessionSearchPromisesUserMap.FindChecked(Params.LocalAccountId);
656 Если (bWasSuccessful)
658   Объявляет — TSharedRef<FOnlineSessionSearch>& PendingV1SessionSearch = PendingV1SessionSearchesPerUser.FindChecked(Params.LocalAccountId);
660   Объявляет — TArray<TSharedRef<FSessionCommon>> FoundSessions = BuildV2SessionSearchResults(PendingV1SessionSearch->SearchResults);
661   Перебор — for (const TSharedRef<FSessionCommon>& FoundSession : FoundSessions)
663     Вызывает AddSearchResult(FoundSession, Params.LocalAccountId)
666   Объявляет — TArray<FOnlineSessionId> SearchResults = SearchResultsUserMap.FindOrAdd(Params.LocalAccountId);
667   Вызывает Promise.EmplaceValue(FFindSessions::Result{ SearchResults })
669 Иначе
671   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
674 Вызывает CurrentSessionSearchPromisesUserMap.Remove(Params.LocalAccountId)
675 Вызывает PendingV1SessionSearchesPerUser.Remove(Params.LocalAccountId)
```

<a id="sym-548940"></a>

## UE::Online::FSessionsOSSAdapter::CheckState

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 686 · function

```
TOptional<FOnlineError> UE::Online::FSessionsOSSAdapter::CheckState(const FFindSessions::Params & Params) const
```

AST · строки 686–709

```
688 Если (TOptional<FOnlineError> BaseCheck = Super::CheckState(Params))
690   Возвращает BaseCheck
693 Объявляет — const FUniqueNetIdRef LocalAccountId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId).ToSharedRef();
694 Если (!LocalAccountId->IsValid())
696   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSessionsOSSAdapter::FindSessionsImpl] UniqueId not found for LocalAccountId %ls", *ToLogString(Params.LocalAccountId))
698   Возвращает TOptional<FOnlineError>(Errors::InvalidUser())
701 Если (PendingV1SessionSearchesPerUser.Contains(Params.LocalAccountId))
703   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSessionsOSSAdapter::FindSessionsImpl] Session search already in progress for LocalAccountId %ls", *ToLogString(Params.LocalAccountId))
705   Возвращает TOptional<FOnlineError>(Errors::AlreadyPending())
708 Возвращает TOptional<FOnlineError>()
```

<a id="sym-548941"></a>

## UE::Online::FSessionsOSSAdapter::StartMatchmakingImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 711 · function

```
TFuture<TOnlineResult<FStartMatchmaking>> UE::Online::FSessionsOSSAdapter::StartMatchmakingImpl(const FStartMatchmaking::Params & Params)
```

AST · строки 711–753

```
713 Объявляет — TPromise<TOnlineResult<FStartMatchmaking>> Promise;
714 Объявляет — TFuture<TOnlineResult<FStartMatchmaking>> Future = Promise.GetFuture();
716 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
718 Объявляет — TArray<FSessionMatchmakingUser> MatchMakingUsers;
719 Объявляет — FSessionMatchmakingUser NewMatchMakingUser { ServicesOSSAdapter.GetAccountIdRegistry().GetIdValue(Params.SessionCreationParameters.LocalAccountId).ToSharedRef() };
720 Вызывает MatchMakingUsers.Add(NewMatchMakingUser)
722 Объявляет — FOnlineSessionSettings NewSessionSettings = BuildV1SettingsForCreate(Params.SessionCreationParameters);
725 Объявляет — FFindSessions::Params FindSessionsParams;
726 Записывает в FindSessionsParams.bFindLANSessions значение false
727 Записывает в FindSessionsParams.Filters значение Params.SessionSearchFilters
728 Записывает в FindSessionsParams.LocalAccountId значение Params.SessionCreationParameters.LocalAccountId
729 Записывает в FindSessionsParams.MaxResults значение 1
731 Объявляет — TSharedRef<FOnlineSessionSearch>& SessionSearch = PendingV1SessionSearchesPerUser.Emplace(Params.SessionCreationParameters.LocalAccountId, BuildV1SessionSearch(FindSessionsParams));
733 Вызывает SessionsInterface->StartMatchmaking(MatchMakingUsers, Params.SessionCreationParameters.SessionName, NewSessionSettings, SessionSearch, *MakeDelegateAdapter(this, [this, Promise = MoveTemp(Promise), Params](FName SessionName, const ::FOnlineError& ErrorDetails, const FSessionMatchmakingResults& Results) mutable { if (!ErrorDetails.bSucceeded) { Promise.EmplaceValue(Errors::FromOssError(ErrorDetails)); return; } TSharedRef<FSessionCommon> V2Session = BuildV2Session(SessionsInterface->GetNamedSession(SessionName)); AddSessionWithReferences(V2Session, Params.SessionCreationParameters.SessionName, Params.SessionCreationParameters.LocalAccountId, Params.SessionCreationParameters.bPresenceEnabled); Promise.EmplaceValue(FStartMatchmaking::Result{ }); FSessionJoined Event{ { Params.SessionCreationParameters.LocalAccountId }, V2Session->GetSessionId()}; SessionEvents.OnSessionJoined.Broadcast(Event); }))
752 Возвращает Future
```

<a id="sym-548942"></a>

## UE::Online::FSessionsOSSAdapter::StartMatchmakingImpl::__anon2948b9f40d02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 734 · function

```
UE::Online::FSessionsOSSAdapter::StartMatchmakingImpl::__anon2948b9f40d02(FName SessionName, const ::FOnlineError& ErrorDetails, const FSessionMatchmakingResults& Results)
```

Лямбда AST · строки 734–750

```
733 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
735 Если (!ErrorDetails.bSucceeded)
737   Вызывает Promise.EmplaceValue(Errors::FromOssError(ErrorDetails))
738   Завершает вызов без значения
741 Объявляет — TSharedRef<FSessionCommon> V2Session = BuildV2Session(SessionsInterface->GetNamedSession(SessionName));
743 Вызывает AddSessionWithReferences(V2Session, Params.SessionCreationParameters.SessionName, Params.SessionCreationParameters.LocalAccountId, Params.SessionCreationParameters.bPresenceEnabled)
745 Вызывает Promise.EmplaceValue(FStartMatchmaking::Result{ })
747 Объявляет — FSessionJoined Event{ { Params.SessionCreationParameters.LocalAccountId }, V2Session->GetSessionId()};
749 Вызывает SessionEvents.OnSessionJoined.Broadcast(Event)
```

<a id="sym-548943"></a>

## UE::Online::FSessionsOSSAdapter::JoinSessionImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 755 · function

```
TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsOSSAdapter::JoinSessionImpl(const FJoinSession::Params & Params)
```

AST · строки 755–821

```
757 Объявляет — TPromise<TOnlineResult<FJoinSession>> Promise;
758 Объявляет — TFuture<TOnlineResult<FJoinSession>> Future = Promise.GetFuture();
760 Вызывает MakeMulticastAdapter(this, SessionsInterface->OnJoinSessionCompleteDelegates, [this, Promise = MoveTemp(Promise), Params](FName SessionName, EOnJoinSessionCompleteResult::Type Result) mutable { if (Result != EOnJoinSessionCompleteResult::Success) { Promise.EmplaceValue(Errors::RequestFailure()); return; } TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId }); if (GetSessionByIdResult.IsError()) { // If no result is found, the id might be expired, which we should notify if (GetSessionIdRegistry().IsHandleExpired(Params.SessionId)) { UE_LOGF(LogOnlineServices, Warning, "[%ls] SessionId parameter [%ls] is expired. Please call FindSessions to get an updated list of available sessions ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId)); } Promise.EmplaceValue(MoveTemp(GetSessionByIdResult.GetErrorValue())); return; } TSharedRef<const ISession> FoundSession = GetSessionByIdResult.GetOkValue().Session; AddSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled); // After successfully joining a session, we'll remove all related invites if any are found ClearSessionInvitesForSession(Params.LocalAccountId, FoundSession->GetSessionId()); Promise.EmplaceValue(FJoinSession::Result{ }); FSessionJoined Event{ { Params.LocalAccountId }, FoundSession->GetSessionId() }; SessionEvents.OnSessionJoined.Broadcast(Event); })
796 Объявляет — TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId });
797 Если (GetSessionByIdResult.IsError())
799   Вызывает Promise.EmplaceValue(GetSessionByIdResult.GetErrorValue())
800   Возвращает Future
803 Объявляет — const TSharedRef<const ISession>& FoundSession = GetSessionByIdResult.GetOkValue().Session;
805 Объявляет — const FUniqueNetIdPtr LocalAccountIdPtr = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
806 Вызывает check(LocalAccountIdPtr.IsValid())
807 Объявляет — const FUniqueNetIdRef LocalAccountId = LocalAccountIdPtr.ToSharedRef();
809 Объявляет — FOnlineSessionSearchResult SearchResult;
811 Если (const FCustomSessionSetting* PingInMs = FoundSession->GetSessionSettings().CustomSettings.Find(OSS_ADAPTER_SESSIONS_PING_IN_MS))
813   Записывает в SearchResult.PingInMs значение (int32)PingInMs->Data.GetInt64()
816 Записывает в SearchResult.Session значение BuildV1Session(FoundSession)
818 Вызывает SessionsInterface->JoinSession(*LocalAccountId, Params.SessionName, SearchResult)
820 Возвращает Future
```

<a id="sym-548944"></a>

## UE::Online::FSessionsOSSAdapter::JoinSessionImpl::__anon2948b9f40e02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 762 · function

```
UE::Online::FSessionsOSSAdapter::JoinSessionImpl::__anon2948b9f40e02(FName SessionName, EOnJoinSessionCompleteResult::Type Result)
```

Лямбда AST · строки 762–794

```
761 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
763 Если (Result != EOnJoinSessionCompleteResult::Success)
765   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
766   Завершает вызов без значения
769 Объявляет — TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId });
770 Если (GetSessionByIdResult.IsError())
773   Если (GetSessionIdRegistry().IsHandleExpired(Params.SessionId))
775     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%ls] SessionId parameter [%ls] is expired. Please call FindSessions to get an updated list of available sessions ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
778   Вызывает Promise.EmplaceValue(MoveTemp(GetSessionByIdResult.GetErrorValue()))
779   Завершает вызов без значения
782 Объявляет — TSharedRef<const ISession> FoundSession = GetSessionByIdResult.GetOkValue().Session;
784 Вызывает AddSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled)
787 Вызывает ClearSessionInvitesForSession(Params.LocalAccountId, FoundSession->GetSessionId())
789 Вызывает Promise.EmplaceValue(FJoinSession::Result{ })
791 Объявляет — FSessionJoined Event{ { Params.LocalAccountId }, FoundSession->GetSessionId() };
793 Вызывает SessionEvents.OnSessionJoined.Broadcast(Event)
```

<a id="sym-548945"></a>

## UE::Online::FSessionsOSSAdapter::CheckState

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 823 · function

```
TOptional<FOnlineError> UE::Online::FSessionsOSSAdapter::CheckState(const FJoinSession::Params & Params) const
```

AST · строки 823–839

```
825 Если (TOptional<FOnlineError> BaseCheck = Super::CheckState(Params))
827   Возвращает BaseCheck
830 Объявляет — const FUniqueNetIdRef LocalAccountId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId).ToSharedRef();
831 Если (!LocalAccountId->IsValid())
833   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] UniqueId not found for LocalAccountId %ls", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
835   Возвращает TOptional<FOnlineError>(Errors::InvalidUser())
838 Возвращает TOptional<FOnlineError>()
```

<a id="sym-548946"></a>

## UE::Online::FSessionsOSSAdapter::AddSessionMemberImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 841 · function

```
TFuture<TOnlineResult<FAddSessionMember>> UE::Online::FSessionsOSSAdapter::AddSessionMemberImpl(const FAddSessionMember::Params & Params)
```

AST · строки 841–870

```
843 Объявляет — TPromise<TOnlineResult<FAddSessionMember>> Promise;
844 Объявляет — TFuture<TOnlineResult<FAddSessionMember>> Future = Promise.GetFuture();
846 Вызывает MakeMulticastAdapter(this, SessionsInterface->OnRegisterPlayersCompleteDelegates, [this, Promise = MoveTemp(Promise), Params](FName SessionName, const TArray<FUniqueNetIdRef>& Players, bool bWasSuccessful) mutable { if (bWasSuccessful) { Promise.EmplaceValue(FAddSessionMember::Result{ }); } else { Promise.EmplaceValue(Errors::RequestFailure()); } })
859 Объявляет — FAuthOSSAdapter* Auth = Services.Get<FAuthOSSAdapter>();
860 Объявляет — TArray<FUniqueNetIdRef> TargetUserNetIds;
861 Объявляет — FUniqueNetIdRef TargetUserNetId = Auth->GetUniqueNetId(Params.LocalAccountId).ToSharedRef();
862 Если (TargetUserNetId->IsValid())
864   Вызывает TargetUserNetIds.Add(TargetUserNetId)
867 Вызывает SessionsInterface->RegisterPlayers(Params.SessionName, TargetUserNetIds)
869 Возвращает Future
```

<a id="sym-548947"></a>

## UE::Online::FSessionsOSSAdapter::AddSessionMemberImpl::__anon2948b9f40f02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 848 · function

```
UE::Online::FSessionsOSSAdapter::AddSessionMemberImpl::__anon2948b9f40f02(FName SessionName, const TArray<FUniqueNetIdRef>& Players, bool bWasSuccessful)
```

Лямбда AST · строки 848–857

```
847 Захват лямбды — [this, Promise = MoveTemp(Promise), Params]
849 Если (bWasSuccessful)
851   Вызывает Promise.EmplaceValue(FAddSessionMember::Result{ })
853 Иначе
855   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
```

<a id="sym-548948"></a>

## UE::Online::FSessionsOSSAdapter::RemoveSessionMemberImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 872 · function

```
TFuture<TOnlineResult<FRemoveSessionMember>> UE::Online::FSessionsOSSAdapter::RemoveSessionMemberImpl(const FRemoveSessionMember::Params & Params)
```

AST · строки 872–901

```
874 Объявляет — TPromise<TOnlineResult<FRemoveSessionMember>> Promise;
875 Объявляет — TFuture<TOnlineResult<FRemoveSessionMember>> Future = Promise.GetFuture();
877 Вызывает MakeMulticastAdapter(this, SessionsInterface->OnUnregisterPlayersCompleteDelegates, [this, Promise = MoveTemp(Promise)](FName SessionName, const TArray<FUniqueNetIdRef>& Players, bool bWasSuccessful) mutable { if (bWasSuccessful) { Promise.EmplaceValue(FRemoveSessionMember::Result{ }); } else { Promise.EmplaceValue(Errors::RequestFailure()); } })
890 Объявляет — FAuthOSSAdapter* Auth = Services.Get<FAuthOSSAdapter>();
891 Объявляет — TArray<FUniqueNetIdRef> TargetUserNetIds;
892 Объявляет — FUniqueNetIdRef TargetUserNetId = Auth->GetUniqueNetId(Params.LocalAccountId).ToSharedRef();
893 Если (TargetUserNetId->IsValid())
895   Вызывает TargetUserNetIds.Add(TargetUserNetId)
898 Вызывает SessionsInterface->UnregisterPlayers(Params.SessionName, TargetUserNetIds)
900 Возвращает Future
```

<a id="sym-548949"></a>

## UE::Online::FSessionsOSSAdapter::RemoveSessionMemberImpl::__anon2948b9f41002

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 879 · function

```
UE::Online::FSessionsOSSAdapter::RemoveSessionMemberImpl::__anon2948b9f41002(FName SessionName, const TArray<FUniqueNetIdRef>& Players, bool bWasSuccessful)
```

Лямбда AST · строки 879–888

```
878 Захват лямбды — [this, Promise = MoveTemp(Promise)]
880 Если (bWasSuccessful)
882   Вызывает Promise.EmplaceValue(FRemoveSessionMember::Result{ })
884 Иначе
886   Вызывает Promise.EmplaceValue(Errors::RequestFailure())
```

<a id="sym-548950"></a>

## UE::Online::FSessionsOSSAdapter::SendSessionInviteImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 903 · function

```
TFuture<TOnlineResult<FSendSessionInvite>> UE::Online::FSessionsOSSAdapter::SendSessionInviteImpl(const FSendSessionInvite::Params & Params)
```

AST · строки 903–929

```
905 Объявляет — TPromise<TOnlineResult<FSendSessionInvite>> Promise;
906 Объявляет — TFuture<TOnlineResult<FSendSessionInvite>> Future = Promise.GetFuture();
908 Объявляет — FAuthOSSAdapter* Auth = Services.Get<FAuthOSSAdapter>();
910 Объявляет — const FUniqueNetIdPtr LocalAccountIdPtr = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
911 Вызывает check(LocalAccountIdPtr.IsValid())
912 Объявляет — const FUniqueNetIdRef LocalAccountId = LocalAccountIdPtr.ToSharedRef();
914 Объявляет — TArray<FUniqueNetIdRef> TargetUserNetIds;
915 Перебор — for (const FAccountId& TargetUser : Params.TargetUsers)
917   Объявляет — FUniqueNetIdRef TargetUserNetId = Auth->GetUniqueNetId(TargetUser).ToSharedRef();
918   Если (TargetUserNetId->IsValid())
920     Вызывает TargetUserNetIds.Add(TargetUserNetId)
924 Вызывает SessionsInterface->SendSessionInviteToFriends(*LocalAccountId, Params.SessionName, TargetUserNetIds)
926 Вызывает Promise.EmplaceValue(FSendSessionInvite::Result{ })
928 Возвращает Future
```

<a id="sym-548951"></a>

## UE::Online::FSessionsOSSAdapter::CheckState

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 931 · function

```
TOptional<FOnlineError> UE::Online::FSessionsOSSAdapter::CheckState(const FSendSessionInvite::Params & Params) const
```

AST · строки 931–947

```
933 Если (TOptional<FOnlineError> BaseCheck = Super::CheckState(Params))
935   Возвращает BaseCheck
938 Объявляет — const FUniqueNetIdRef LocalAccountId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId).ToSharedRef();
939 Если (!LocalAccountId->IsValid())
941   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%ls] UniqueId not found for LocalAccountId %ls", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.LocalAccountId))
943   Возвращает TOptional<FOnlineError>(Errors::InvalidUser())
946 Возвращает TOptional<FOnlineError>()
```

<a id="sym-548952"></a>

## UE::Online::FSessionsOSSAdapter::GetResolvedConnectString

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 949 · function

```
TOnlineResult<FGetResolvedConnectString> UE::Online::FSessionsOSSAdapter::GetResolvedConnectString(const FGetResolvedConnectString::Params & Params)
```

AST · строки 949–981

```
951 Если (Params.SessionId.IsValid())
953   Объявляет — TOnlineResult<FGetSessionById> Result = GetSessionById({ Params.SessionId });
954   Если (Result.IsOk())
956     Объявляет — FOnlineSessionSearchResult SearchResult;
957     Записывает в SearchResult.Session значение BuildV1Session(Result.GetOkValue().Session)
959     Объявляет — FString ConnectString;
961     Если (SessionsInterface->GetResolvedConnectString(SearchResult, Params.PortType, ConnectString))
963       Возвращает TOnlineResult<FGetResolvedConnectString>({ ConnectString })
965     Иначе
967       Возвращает TOnlineResult<FGetResolvedConnectString>(Errors::RequestFailure())
970   Иначе
972     Возвращает TOnlineResult<FGetResolvedConnectString>(Result.GetErrorValue())
975 Иначе
978   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSessionsOSSAdapter::GetResolvedConnectString] Invalid SessionId %ls", *ToLogString(Params.SessionId))
979   Возвращает TOnlineResult<FGetResolvedConnectString>(Errors::InvalidParams())
```

<a id="sym-548953"></a>

## UE::Online::FSessionsOSSAdapter::UpdateV2Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 983 · function

```
bool UE::Online::FSessionsOSSAdapter::UpdateV2Session(const FName & SessionName)
```

AST · строки 983–1002

```
985 Объявляет — bool bResult = false;
987 Если (FNamedOnlineSession* NamedOnlineSession = SessionsInterface->GetNamedSession(SessionName))
989   Объявляет — TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ SessionName });
990   Если (GetMutableSessionByNameResult.IsOk())
993     Объявляет — TSharedRef<FSessionCommon>& FoundSession = GetMutableSessionByNameResult.GetOkValue().Session;
995     Записывает в FoundSession значение BuildV2Session(NamedOnlineSession)
997     Записывает в bResult значение true
1001 Возвращает bResult
```

<a id="sym-548954"></a>

## UE::Online::FSessionsOSSAdapter::BuildV1SettingsForCreate

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1004 · function

```
FOnlineSessionSettings UE::Online::FSessionsOSSAdapter::BuildV1SettingsForCreate(const FCreateSession::Params & Params) const
```

AST · строки 1004–1049

```
1006 Объявляет — FOnlineSessionSettings Result;
1008 Записывает в Result.bAllowInvites значение Params.SessionSettings.bAllowNewMembers
1009 Записывает в Result.bAllowJoinInProgress значение Params.SessionSettings.bAllowNewMembers
1010 Записывает в Result.bAllowJoinViaPresence значение Params.SessionSettings.bAllowNewMembers
1011 Записывает в Result.bAllowJoinViaPresenceFriendsOnly значение Params.SessionSettings.bAllowNewMembers
1012 Записывает в Result.bAntiCheatProtected значение Params.bAntiCheatProtected
1013 Записывает в Result.bIsDedicated значение IsRunningDedicatedServer()
1014 Записывает в Result.bIsLANMatch значение Params.bIsLANSession
1015 Записывает в Result.bShouldAdvertise значение Params.SessionSettings.bAllowNewMembers
1016 Если (const FCustomSessionSetting* BuildUniqueId = Params.SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_BUILD_UNIQUE_ID))
1018   Записывает в Result.BuildUniqueId значение BuildUniqueId->Data.GetInt64()
1020 Если (const FCustomSessionSetting* UseLobbiesIfAvailable = Params.SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_USE_LOBBIES_IF_AVAILABLE))
1022   Записывает в Result.bUseLobbiesIfAvailable значение UseLobbiesIfAvailable->Data.GetBoolean()
1024 Если (const FCustomSessionSetting* UseLobbiesVoiceChatIfAvailable = Params.SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_USE_LOBBIES_VOICE_CHAT_IF_AVAILABLE))
1026   Записывает в Result.bUseLobbiesVoiceChatIfAvailable значение UseLobbiesVoiceChatIfAvailable->Data.GetBoolean()
1029 Записывает в Result.bUsesPresence значение Params.bPresenceEnabled
1031 Если (const FCustomSessionSetting* UsesStats = Params.SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_USES_STATS))
1033   Записывает в Result.bUsesStats значение UsesStats->Data.GetBoolean()
1035 Записывает в Result.NumPrivateConnections значение Params.SessionSettings.NumMaxConnections
1036 Записывает в Result.NumPublicConnections значение Params.SessionSettings.NumMaxConnections
1037 Записывает в Result.SessionIdOverride значение Params.SessionIdOverride
1039 Записывает в Result.Settings значение GetV1SessionSettings(Params.SessionSettings.CustomSettings)
1040 Вызывает Result.Settings.Add(OSS_ADAPTER_SESSIONS_SCHEMA_NAME, Params.SessionSettings.SchemaName.ToString())
1041 Вызывает Result.Settings.Add(SETTING_SESSION_TEMPLATE_NAME, Params.SessionSettings.SchemaName.ToString())
1042 Вызывает Result.Settings.Add(OSS_ADAPTER_SESSIONS_ALLOW_SANCTIONED_PLAYERS, Params.bAllowSanctionedPlayers)
1044 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
1046 Вызывает Result.MemberSettings.Add(ServicesOSSAdapter.GetAccountIdRegistry().GetIdValue(Params.LocalAccountId).ToSharedRef())
1048 Возвращает Result
```

<a id="sym-548955"></a>

## UE::Online::FSessionsOSSAdapter::BuildV1SettingsForUpdate

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1051 · function

```
FOnlineSessionSettings UE::Online::FSessionsOSSAdapter::BuildV1SettingsForUpdate(const FAccountId & LocalAccountId,const TSharedRef<ISession> & Session,const FSessionSettings & SessionSettings) const
```

AST · строки 1051–1104

```
1053 Объявляет — FOnlineSessionSettings Result;
1055 Записывает в Result.bAllowInvites значение SessionSettings.bAllowNewMembers
1056 Записывает в Result.bAllowJoinInProgress значение SessionSettings.bAllowNewMembers
1057 Записывает в Result.bAllowJoinViaPresence значение SessionSettings.bAllowNewMembers
1058 Записывает в Result.bAllowJoinViaPresenceFriendsOnly значение SessionSettings.bAllowNewMembers
1059 Вызывает Result.Settings.Add(OSS_ADAPTER_SESSIONS_ALLOW_SANCTIONED_PLAYERS, Session->GetSessionInfo().bAllowSanctionedPlayers)
1060 Записывает в Result.bAntiCheatProtected значение Session->GetSessionInfo().bAntiCheatProtected
1061 Записывает в Result.bIsDedicated значение Session->GetSessionInfo().bIsDedicatedServerSession
1062 Записывает в Result.bIsLANMatch значение Session->GetSessionInfo().bIsLANSession
1063 Записывает в Result.bShouldAdvertise значение SessionSettings.bAllowNewMembers
1064 Если (const FCustomSessionSetting* BuildUniqueId = SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_BUILD_UNIQUE_ID))
1066   Записывает в Result.BuildUniqueId значение BuildUniqueId->Data.GetInt64()
1068 Если (const FCustomSessionSetting* BuildUniqueId = SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_USE_LOBBIES_IF_AVAILABLE))
1070   Записывает в Result.bUseLobbiesIfAvailable значение BuildUniqueId->Data.GetBoolean()
1072 Если (const FCustomSessionSetting* BuildUniqueId = SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_USE_LOBBIES_VOICE_CHAT_IF_AVAILABLE))
1074   Записывает в Result.bUseLobbiesVoiceChatIfAvailable значение BuildUniqueId->Data.GetBoolean()
1077 Записывает в Result.bUsesPresence значение false
1078 Объявляет — TOnlineResult<FIsPresenceSession> IsPresenceSessionResult = IsPresenceSession({ LocalAccountId, Session->GetSessionId() });
1079 Если (IsPresenceSessionResult.IsOk())
1081   Записывает в Result.bUsesPresence значение IsPresenceSessionResult.GetOkValue().bIsPresenceSession
1084 Если (const FCustomSessionSetting* BuildUniqueId = SessionSettings.CustomSettings.Find(OSS_ADAPTER_SESSIONS_USES_STATS))
1086   Записывает в Result.bUsesStats значение BuildUniqueId->Data.GetBoolean()
1088 Записывает в Result.NumPrivateConnections значение SessionSettings.NumMaxConnections
1089 Записывает в Result.NumPublicConnections значение SessionSettings.NumMaxConnections
1090 Записывает в Result.SessionIdOverride значение Session->GetSessionInfo().SessionIdOverride
1092 Записывает в Result.Settings значение GetV1SessionSettings(SessionSettings.CustomSettings)
1093 Вызывает Result.Settings.Add(OSS_ADAPTER_SESSIONS_SCHEMA_NAME, SessionSettings.SchemaName.ToString())
1094 Вызывает Result.Settings.Add(SETTING_SESSION_TEMPLATE_NAME, SessionSettings.SchemaName.ToString())
1096 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
1098 Перебор — for (const FAccountId& SessionMember : Session->GetSessionMembers())
1100   Вызывает Result.MemberSettings.Add(ServicesOSSAdapter.GetAccountIdRegistry().GetIdValue(SessionMember).ToSharedRef())
1103 Возвращает Result
```

<a id="sym-548956"></a>

## UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1106 · function

```
void UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1Session(const FOnlineSession * InSession,TSharedRef<FSessionOSSAdapter> & OutSession) const
```

AST · строки 1106–1128

```
1108 Записывает в OutSession->SessionSettings.NumMaxConnections значение FMath::Max(InSession->SessionSettings.NumPrivateConnections, InSession->SessionSettings.NumPublicConnections)
1110 Объявляет — FString SchemaNameStr;
1111 Вызывает InSession->SessionSettings.Get(OSS_ADAPTER_SESSIONS_SCHEMA_NAME, SchemaNameStr)
1112 Записывает в OutSession->SessionSettings.SchemaName значение FSchemaId(SchemaNameStr)
1114 Записывает в OutSession->SessionSettings.CustomSettings значение GetV2SessionSettings(InSession->SessionSettings.Settings)
1116 Объявляет — FCustomSessionSetting BuildUniqueId;
1117 Вызывает BuildUniqueId.Data.Set((int64)InSession->SessionSettings.BuildUniqueId)
1118 Вызывает OutSession->SessionSettings.CustomSettings.Add(OSS_ADAPTER_SESSIONS_BUILD_UNIQUE_ID, BuildUniqueId)
1120 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
1122 Перебор — for (const TPair<FUniqueNetIdRef, ::FSessionSettings>& Entry : InSession->SessionSettings.MemberSettings)
1124   Объявляет — FAccountId SessionMemberId = ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(Entry.Key);
1126   Вызывает OutSession->SessionMembers.Emplace(SessionMemberId)
```

<a id="sym-548957"></a>

## UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1NamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1130 · function

```
void UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1NamedSession(const FNamedOnlineSession * InSession,TSharedRef<FSessionOSSAdapter> & OutSession) const
```

AST · строки 1130–1145

```
1132 Объявляет — bool bPublicJoinable, bFriendJoinable, bInviteOnly, bAllowInvites;
1133 Вызывает InSession->GetJoinability(bPublicJoinable, bFriendJoinable, bInviteOnly, bAllowInvites)
1135 Записывает в OutSession->SessionSettings.bAllowNewMembers значение bPublicJoinable || bFriendJoinable || bInviteOnly
1136 Записывает в OutSession->SessionSettings.JoinPolicy значение bInviteOnly ? ESessionJoinPolicy::InviteOnly : bFriendJoinable ? ESessionJoinPolicy::FriendsOnly : ESessionJoinPolicy::Public
1138 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
1141 Перебор — for (const FUniqueNetIdRef& RegisteredPlayer : InSession->RegisteredPlayers)
1143   Вызывает OutSession->SessionMembers.Emplace(ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(RegisteredPlayer))
```

<a id="sym-548958"></a>

## UE::Online::FSessionsOSSAdapter::BuildV1Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1147 · function

```
FOnlineSession UE::Online::FSessionsOSSAdapter::BuildV1Session(const TSharedRef<const ISession> InSession) const
```

AST · строки 1147–1150

```
1149 Возвращает FOnlineSession(FSessionOSSAdapter::Cast(*InSession).GetV1Session())
```

<a id="sym-548959"></a>

## UE::Online::FSessionsOSSAdapter::BuildV2Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1152 · function

```
TSharedRef<FSessionCommon> UE::Online::FSessionsOSSAdapter::BuildV2Session(const FNamedOnlineSession * InSession) const
```

AST · строки 1152–1171

```
1154 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
1156 Объявляет — TSharedRef<FSessionOSSAdapter> Session = MakeShared<FSessionOSSAdapter>(*InSession, GetSessionIdRegistry().FindOrAddHandle(InSession->SessionInfo->GetSessionId().AsShared()));
1159 Если (InSession->LocalOwnerId)
1161   Записывает в Session->OwnerAccountId значение ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(InSession->LocalOwnerId->AsShared())
1163 Иначе
1163   Если (InSession->OwningUserId)
1165     Записывает в Session->OwnerAccountId значение ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(InSession->OwningUserId->AsShared())
1168 Вызывает WriteV2SessionSettingsFromV1NamedSession(InSession, Session)
1170 Возвращает Session
```

<a id="sym-548960"></a>

## UE::Online::FSessionsOSSAdapter::BuildV2Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1173 · function

```
TSharedRef<FSessionCommon> UE::Online::FSessionsOSSAdapter::BuildV2Session(const FOnlineSession * InSession) const
```

AST · строки 1173–1182

```
1175 Объявляет — FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
1177 Объявляет — TSharedRef<FSessionOSSAdapter> Session = MakeShared<FSessionOSSAdapter>(*InSession, GetSessionIdRegistry().FindOrAddHandle(InSession->SessionInfo->GetSessionId().AsShared()));
1179 Вызывает WriteV2SessionSettingsFromV1Session(InSession, Session)
1181 Возвращает Session
```

<a id="sym-548961"></a>

## UE::Online::FSessionsOSSAdapter::BuildV2SessionSearchResults

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1184 · function

```
TArray<TSharedRef<FSessionCommon>> UE::Online::FSessionsOSSAdapter::BuildV2SessionSearchResults(const TArray<FOnlineSessionSearchResult> & SessionSearchResults) const
```

AST · строки 1184–1200

```
1186 Объявляет — TArray<TSharedRef<FSessionCommon>> FoundSessions;
1188 Перебор — for (const FOnlineSessionSearchResult& SearchResult : SessionSearchResults)
1190   Объявляет — TSharedRef<FSessionCommon> FoundSession = BuildV2Session(&SearchResult.Session);
1192   Объявляет — FCustomSessionSetting PingInMs;
1193   Вызывает PingInMs.Data.Set((int64)SearchResult.PingInMs)
1194   Вызывает FoundSession->SessionSettings.CustomSettings.Emplace(OSS_ADAPTER_SESSIONS_PING_IN_MS, PingInMs)
1196   Вызывает FoundSessions.Add(FoundSession)
1199 Возвращает FoundSessions
```

<a id="sym-548962"></a>

## UE::Online::FSessionsOSSAdapter::GetAccountIdAndSessionIdFromNamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1202 · function

```
bool UE::Online::FSessionsOSSAdapter::GetAccountIdAndSessionIdFromNamedSession(const FName & SessionName,FAccountId & AccountId,FOnlineSessionId & OnlineSessionId) const
```

AST · строки 1202–1213

```
1204 Если (GetV2SessionCreatorFromV1NamedSession(SessionName, AccountId))
1206   Если (GetV2SessionIdFromV1NamedSession(SessionName, OnlineSessionId))
1208     Возвращает true
1212 Возвращает false
```

<a id="sym-548963"></a>

## UE::Online::FSessionsOSSAdapter::GetV2SessionIdFromV1NamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1215 · function

```
bool UE::Online::FSessionsOSSAdapter::GetV2SessionIdFromV1NamedSession(const FName & SessionName,FOnlineSessionId & OnlineSessionId) const
```

AST · строки 1215–1226

```
1217 Объявляет — const FNamedOnlineSession* NamedOnlineSession = SessionsInterface->GetNamedSession(SessionName);
1218 Если (NamedOnlineSession)
1220   Объявляет — const FUniqueNetIdRef SessionUniqueNetIdRef = NamedOnlineSession->SessionInfo->GetSessionId().AsShared();
1221   Записывает в OnlineSessionId значение GetSessionIdRegistry().FindOrAddHandle(SessionUniqueNetIdRef)
1222   Возвращает true
1225 Возвращает false
```

<a id="sym-548964"></a>

## UE::Online::FSessionsOSSAdapter::GetV2SessionCreatorFromV1NamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1228 · function

```
bool UE::Online::FSessionsOSSAdapter::GetV2SessionCreatorFromV1NamedSession(const FName & SessionName,FAccountId & AccountId) const
```

AST · строки 1228–1246

```
1230 Объявляет — const FNamedOnlineSession* NamedOnlineSession = SessionsInterface->GetNamedSession(SessionName);
1231 Если (NamedOnlineSession)
1233   Объявляет — const FUniqueNetIdPtr LocalOwnerIdPtr = NamedOnlineSession->OwningUserId;
1234   Если (LocalOwnerIdPtr.IsValid())
1236     Объявляет — const FOnlineServicesOSSAdapter& ServicesOSSAdapter = static_cast<FOnlineServicesOSSAdapter&>(Services);
1237     Записывает в AccountId значение ServicesOSSAdapter.GetAccountIdRegistry().FindOrAddHandle(LocalOwnerIdPtr->AsShared())
1238     Если (AccountId.IsValid())
1240       Возвращает true
1245 Возвращает false
```

<a id="sym-548965"></a>

## UE::Online::FSessionsOSSAdapter::GetSessionIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1248 · function

```
FOnlineSessionIdRegistryOSSAdapter & UE::Online::FSessionsOSSAdapter::GetSessionIdRegistry() const
```

Границы Ctags · строки 1248–1253

```
1250 Объявляет — FOnlineSessionIdRegistryOSSAdapter* SessionIdRegistry = static_cast<FOnlineSessionIdRegistryOSSAdapter*>(FOnlineIdRegistryRegistry::Get().GetSessionIdRegistry(Services.GetServicesProvider()));
1251 Вызывает check(SessionIdRegistry)
1252 Возвращает *SessionIdRegistry
```

<a id="sym-548966"></a>

## UE::Online::FSessionsOSSAdapter::GetSessionInviteIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SessionsOSSAdapter.cpp, строка 1255 · function

```
FOnlineSessionInviteIdRegistryOSSAdapter & UE::Online::FSessionsOSSAdapter::GetSessionInviteIdRegistry() const
```

Границы Ctags · строки 1255–1260

```
1257 Объявляет — FOnlineSessionInviteIdRegistryOSSAdapter* SessionInviteIdRegistry = static_cast<FOnlineSessionInviteIdRegistryOSSAdapter*>(FOnlineIdRegistryRegistry::Get().GetSessionInviteIdRegistry(Services.GetServicesProvider()));
1258 Вызывает check(SessionInviteIdRegistry)
1259 Возвращает *SessionInviteIdRegistry
```

<a id="sym-548967"></a>

## UE::Online::InviteStatusToRelationship

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 15 · function

```
ERelationship UE::Online::InviteStatusToRelationship(EInviteStatus::Type Status)
```

AST · строки 15–26

```
17 Выбор ветви — switch (Status)
19   Ветка default
20   Ветка EInviteStatus::Accepted
20     Возвращает ERelationship::Friend
21   Ветка EInviteStatus::PendingInbound
21     Возвращает ERelationship::InviteSent
22   Ветка EInviteStatus::PendingOutbound
22     Возвращает ERelationship::InviteReceived
23   Ветка EInviteStatus::Blocked
23     Возвращает ERelationship::Blocked
24   Ветка EInviteStatus::Unknown
24     Возвращает ERelationship::NotFriend
```

<a id="sym-548968"></a>

## UE::Online::FSocialOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 28 · function

```
void UE::Online::FSocialOSSAdapter::PostInitialize()
```

AST · строки 28–38

```
30 Записывает в Auth значение Services.Get<FAuthOSSAdapter>()
31 Записывает в FriendsInt значение static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem().GetFriendsInterface()
33 Цикл — for (int LocalPlayerNum = 0; LocalPlayerNum < MAX_LOCAL_PLAYERS; ++LocalPlayerNum)
35   Записывает в OnFriendsChangedDelegateHandles[LocalPlayerNum] значение FriendsInt->OnFriendsChangeDelegates[LocalPlayerNum].AddThreadSafeSP(this, &FSocialOSSAdapter::OnFriendsChanged)
36   Записывает в OnBlockListChangedDelegateHandles[LocalPlayerNum] значение FriendsInt->OnBlockListChangeDelegates[LocalPlayerNum].AddThreadSafeSP(this, &FSocialOSSAdapter::OnBlockListChanged)
```

<a id="sym-548969"></a>

## UE::Online::FSocialOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 40 · function

```
void UE::Online::FSocialOSSAdapter::PreShutdown()
```

AST · строки 40–47

```
42 Цикл — for (int LocalPlayerNum = 0; LocalPlayerNum < MAX_LOCAL_PLAYERS; ++LocalPlayerNum)
44   Вызывает FriendsInt->OnFriendsChangeDelegates[LocalPlayerNum].Remove(OnFriendsChangedDelegateHandles[LocalPlayerNum])
45   Вызывает FriendsInt->OnBlockListChangeDelegates[LocalPlayerNum].Remove(OnBlockListChangedDelegateHandles[LocalPlayerNum])
```

<a id="sym-548970"></a>

## UE::Online::FSocialOSSAdapter::QueryFriends

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 49 · function

```
TOnlineAsyncOpHandle<FQueryFriends> UE::Online::FSocialOSSAdapter::QueryFriends(FQueryFriends::Params && Params)
```

AST · строки 49–104

```
51 Объявляет — TOnlineAsyncOpRef<FQueryFriends> Op = GetJoinableOp<FQueryFriends>(MoveTemp(Params));
53 Если (Op->IsReady())
55   Возвращает Op->GetHandle()
58 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryFriends>& Op) { int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId); if (LocalUserNum != INDEX_NONE) { const bool bStarted = FriendsInt->ReadFriendsList(LocalUserNum, TEXT(""), *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FQueryFriends>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { TArray<TSharedRef<FOnlineFriend>> OSSFriends; if (FriendsInt->GetFriendsList(LocalUserNum, FString(), OSSFriends)) { TMap<FAccountId, ERelationship> FriendRelationships; for (TSharedRef<FOnlineFriend>& Friend : OSSFriends) { FriendRelationships.Emplace(Auth->GetAccountId(Friend->GetUserId()), InviteStatusToRelationship(Friend->GetInviteStatus())); } Friends.FindOrAdd(PinnedOp->GetParams().LocalAccountId) = MoveTemp(FriendRelationships); } PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } })); if (!bStarted) { Op.SetError(Errors::Unknown()); } } else { Op.SetError(Errors::InvalidParams()); } }) .Enqueue(GetSerialQueue())
103 Возвращает Op->GetHandle()
```

<a id="sym-548971"></a>

## UE::Online::FSocialOSSAdapter::QueryFriends::__anon3cfde2b80102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 59 · function

```
UE::Online::FSocialOSSAdapter::QueryFriends::__anon3cfde2b80102(TOnlineAsyncOp<FQueryFriends>& Op)
```

Лямбда AST · строки 59–100

```
58 Захват лямбды — [this]
60 Объявляет — int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId);
62 Если (LocalUserNum != INDEX_NONE)
64   Объявляет — const bool bStarted = FriendsInt->ReadFriendsList(LocalUserNum, TEXT(""), *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FQueryFriends>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { TArray<TSharedRef<FOnlineFriend>> OSSFriends; if (FriendsInt->GetFriendsList(LocalUserNum, FString(), OSSFriends)) { TMap<FAccountId, ERelationship> FriendRelationships; for (TSharedRef<FOnlineFriend>& Friend : OSSFriends) { FriendRelationships.Emplace(Auth->GetAccountId(Friend->GetUserId()), InviteStatusToRelationship(Friend->GetInviteStatus())); } Friends.FindOrAdd(PinnedOp->GetParams().LocalAccountId) = MoveTemp(FriendRelationships); } PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } }));
91   Если (!bStarted)
93     Вызывает Op.SetError(Errors::Unknown())
96 Иначе
98   Вызывает Op.SetError(Errors::InvalidParams())
```

<a id="sym-548972"></a>

## UE::Online::FSocialOSSAdapter::QueryFriends::__anon3cfde2b80102::__anon3cfde2b80202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 66 · function

```
UE::Online::FSocialOSSAdapter::QueryFriends::__anon3cfde2b80102::__anon3cfde2b80202(int32 LocalUserNum, bool bWasSuccessful, const FString& ListName, const FString& ErrorStr)
```

Лямбда AST · строки 66–89

```
65 Захват лямбды — [this, WeakOp = Op.AsWeak()]
67 Если (TSharedPtr<TOnlineAsyncOp<FQueryFriends>> PinnedOp = WeakOp.Pin())
69   Если (bWasSuccessful)
71     Объявляет — TArray<TSharedRef<FOnlineFriend>> OSSFriends;
72     Если (FriendsInt->GetFriendsList(LocalUserNum, FString(), OSSFriends))
74       Объявляет — TMap<FAccountId, ERelationship> FriendRelationships;
75       Перебор — for (TSharedRef<FOnlineFriend>& Friend : OSSFriends)
77         Вызывает FriendRelationships.Emplace(Auth->GetAccountId(Friend->GetUserId()), InviteStatusToRelationship(Friend->GetInviteStatus()))
79       Записывает в Friends.FindOrAdd(PinnedOp->GetParams().LocalAccountId) значение MoveTemp(FriendRelationships)
82     Вызывает PinnedOp->SetResult({})
84   Иначе
86     Вызывает PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr))
```

<a id="sym-548973"></a>

## UE::Online::FSocialOSSAdapter::GetFriends

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 106 · function

```
TOnlineResult<FGetFriends> UE::Online::FSocialOSSAdapter::GetFriends(FGetFriends::Params && Params)
```

AST · строки 106–139

```
108 Объявляет — int32 LocalUserNum = Auth->GetLocalUserNum(Params.LocalAccountId);
110 Если (LocalUserNum != INDEX_NONE)
112   Объявляет — FGetFriends::Result Result;
114   Объявляет — TArray<TSharedRef<FOnlineFriend>> OSSFriends;
115   Если (FriendsInt->GetFriendsList(LocalUserNum, FString(), OSSFriends))
117     Вызывает Result.Friends.Reserve(OSSFriends.Num())
118     Перебор — for (TSharedRef<FOnlineFriend> Friend : OSSFriends)
120       Объявляет — TSharedRef<FFriend> ResultFriend = MakeShared<FFriend>();
121       Записывает в ResultFriend->FriendId значение Auth->GetAccountId(Friend->GetUserId())
122       Записывает в ResultFriend->DisplayName значение Friend->GetDisplayName()
123       Записывает в ResultFriend->Nickname значение Friend->GetDisplayName()
124       Записывает в ResultFriend->Relationship значение InviteStatusToRelationship(Friend->GetInviteStatus())
126       Вызывает Result.Friends.Emplace(MoveTemp(ResultFriend))
128     Возвращает TOnlineResult<FGetFriends>(Result)
130   Иначе
132     Возвращает TOnlineResult<FGetFriends>(Errors::InvalidUser())
135 Иначе
137   Возвращает TOnlineResult<FGetFriends>(Errors::InvalidUser())
```

<a id="sym-548974"></a>

## UE::Online::FSocialOSSAdapter::SendFriendInvite

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 141 · function

```
TOnlineAsyncOpHandle<FSendFriendInvite> UE::Online::FSocialOSSAdapter::SendFriendInvite(FSendFriendInvite::Params && Params)
```

AST · строки 141–180

```
143 Объявляет — TOnlineAsyncOpRef<FSendFriendInvite> Op = GetOp<FSendFriendInvite>(MoveTemp(Params));
145 Вызывает Op->Then([this](TOnlineAsyncOp<FSendFriendInvite>& Op) { int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId); FUniqueNetIdPtr FriendId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId); if (LocalUserNum == INDEX_NONE || !FriendId) { Op.SetError(Errors::InvalidParams()); return; } const bool bStarted = FriendsInt->SendInvite(LocalUserNum, *FriendId, FString(), *MakeDelegateAdapter(this, [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FSendFriendInvite>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } })); if (!bStarted) { Op.SetError(Errors::Unknown()); } }) .Enqueue(GetSerialQueue())
179 Возвращает Op->GetHandle()
```

<a id="sym-548975"></a>

## UE::Online::FSocialOSSAdapter::SendFriendInvite::__anon3cfde2b80302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 146 · function

```
UE::Online::FSocialOSSAdapter::SendFriendInvite::__anon3cfde2b80302(TOnlineAsyncOp<FSendFriendInvite>& Op)
```

Лямбда AST · строки 146–176

```
145 Захват лямбды — [this]
147 Объявляет — int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId);
148 Объявляет — FUniqueNetIdPtr FriendId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId);
150 Если (LocalUserNum == INDEX_NONE || !FriendId)
152   Вызывает Op.SetError(Errors::InvalidParams())
153   Завершает вызов без значения
156 Объявляет — const bool bStarted = FriendsInt->SendInvite(LocalUserNum, *FriendId, FString(), *MakeDelegateAdapter(this, [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FSendFriendInvite>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } }));
172 Если (!bStarted)
174   Вызывает Op.SetError(Errors::Unknown())
```

<a id="sym-548976"></a>

## UE::Online::FSocialOSSAdapter::SendFriendInvite::__anon3cfde2b80302::__anon3cfde2b80402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 158 · function

```
UE::Online::FSocialOSSAdapter::SendFriendInvite::__anon3cfde2b80302::__anon3cfde2b80402(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr)
```

Лямбда AST · строки 158–170

```
157 Захват лямбды — [WeakOp = Op.AsWeak()]
159 Если (TSharedPtr<TOnlineAsyncOp<FSendFriendInvite>> PinnedOp = WeakOp.Pin())
161   Если (bWasSuccessful)
163     Вызывает PinnedOp->SetResult({})
165   Иначе
167     Вызывает PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr))
```

<a id="sym-548977"></a>

## UE::Online::FSocialOSSAdapter::AcceptFriendInvite

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 182 · function

```
TOnlineAsyncOpHandle<FAcceptFriendInvite> UE::Online::FSocialOSSAdapter::AcceptFriendInvite(FAcceptFriendInvite::Params && Params)
```

AST · строки 182–221

```
184 Объявляет — TOnlineAsyncOpRef<FAcceptFriendInvite> Op = GetOp<FAcceptFriendInvite>(MoveTemp(Params));
186 Вызывает Op->Then([this](TOnlineAsyncOp<FAcceptFriendInvite>& Op) { int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId); FUniqueNetIdPtr FriendId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId); if (LocalUserNum == INDEX_NONE || !FriendId) { Op.SetError(Errors::InvalidParams()); return; } const bool bStarted = FriendsInt->AcceptInvite(LocalUserNum, *FriendId, FString(), *MakeDelegateAdapter(this, [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FAcceptFriendInvite>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } })); if (!bStarted) { Op.SetError(Errors::Unknown()); } }) .Enqueue(GetSerialQueue())
220 Возвращает Op->GetHandle()
```

<a id="sym-548978"></a>

## UE::Online::FSocialOSSAdapter::AcceptFriendInvite::__anon3cfde2b80502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 187 · function

```
UE::Online::FSocialOSSAdapter::AcceptFriendInvite::__anon3cfde2b80502(TOnlineAsyncOp<FAcceptFriendInvite>& Op)
```

Лямбда AST · строки 187–217

```
186 Захват лямбды — [this]
188 Объявляет — int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId);
189 Объявляет — FUniqueNetIdPtr FriendId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId);
191 Если (LocalUserNum == INDEX_NONE || !FriendId)
193   Вызывает Op.SetError(Errors::InvalidParams())
194   Завершает вызов без значения
197 Объявляет — const bool bStarted = FriendsInt->AcceptInvite(LocalUserNum, *FriendId, FString(), *MakeDelegateAdapter(this, [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FAcceptFriendInvite>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } }));
213 Если (!bStarted)
215   Вызывает Op.SetError(Errors::Unknown())
```

<a id="sym-548979"></a>

## UE::Online::FSocialOSSAdapter::AcceptFriendInvite::__anon3cfde2b80502::__anon3cfde2b80602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 199 · function

```
UE::Online::FSocialOSSAdapter::AcceptFriendInvite::__anon3cfde2b80502::__anon3cfde2b80602(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr)
```

Лямбда AST · строки 199–211

```
198 Захват лямбды — [WeakOp = Op.AsWeak()]
200 Если (TSharedPtr<TOnlineAsyncOp<FAcceptFriendInvite>> PinnedOp = WeakOp.Pin())
202   Если (bWasSuccessful)
204     Вызывает PinnedOp->SetResult({})
206   Иначе
208     Вызывает PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr))
```

<a id="sym-548980"></a>

## UE::Online::FSocialOSSAdapter::RejectFriendInvite

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 223 · function

```
TOnlineAsyncOpHandle<FRejectFriendInvite> UE::Online::FSocialOSSAdapter::RejectFriendInvite(FRejectFriendInvite::Params && Params)
```

AST · строки 223–262

```
225 Объявляет — TOnlineAsyncOpRef<FRejectFriendInvite> Op = GetOp<FRejectFriendInvite>(MoveTemp(Params));
227 Вызывает Op->Then([this](TOnlineAsyncOp<FRejectFriendInvite>& Op) { int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId); FUniqueNetIdPtr FriendId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId); if (LocalUserNum == INDEX_NONE || !FriendId) { Op.SetError(Errors::InvalidParams()); return; } MakeMulticastAdapter(this, FriendsInt->OnRejectInviteCompleteDelegates[LocalUserNum], [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FRejectFriendInvite>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } }); if (!FriendsInt->RejectInvite(LocalUserNum, *FriendId, FString())) { Op.SetError(Errors::Unknown()); } }) .Enqueue(GetSerialQueue())
261 Возвращает Op->GetHandle()
```

<a id="sym-548981"></a>

## UE::Online::FSocialOSSAdapter::RejectFriendInvite::__anon3cfde2b80702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 228 · function

```
UE::Online::FSocialOSSAdapter::RejectFriendInvite::__anon3cfde2b80702(TOnlineAsyncOp<FRejectFriendInvite>& Op)
```

Лямбда AST · строки 228–258

```
227 Захват лямбды — [this]
229 Объявляет — int32 LocalUserNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId);
230 Объявляет — FUniqueNetIdPtr FriendId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId);
232 Если (LocalUserNum == INDEX_NONE || !FriendId)
234   Вызывает Op.SetError(Errors::InvalidParams())
235   Завершает вызов без значения
238 Вызывает MakeMulticastAdapter(this, FriendsInt->OnRejectInviteCompleteDelegates[LocalUserNum], [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FRejectFriendInvite>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } })
254 Если (!FriendsInt->RejectInvite(LocalUserNum, *FriendId, FString()))
256   Вызывает Op.SetError(Errors::Unknown())
```

<a id="sym-548982"></a>

## UE::Online::FSocialOSSAdapter::RejectFriendInvite::__anon3cfde2b80702::__anon3cfde2b80802

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 240 · function

```
UE::Online::FSocialOSSAdapter::RejectFriendInvite::__anon3cfde2b80702::__anon3cfde2b80802(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& FriendId, const FString& ListName, const FString& ErrorStr)
```

Лямбда AST · строки 240–252

```
239 Захват лямбды — [WeakOp = Op.AsWeak()]
241 Если (TSharedPtr<TOnlineAsyncOp<FRejectFriendInvite>> PinnedOp = WeakOp.Pin())
243   Если (bWasSuccessful)
245     Вызывает PinnedOp->SetResult({})
247   Иначе
249     Вызывает PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr))
```

<a id="sym-548983"></a>

## UE::Online::FSocialOSSAdapter::QueryBlockedUsers

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 264 · function

```
TOnlineAsyncOpHandle<FQueryBlockedUsers> UE::Online::FSocialOSSAdapter::QueryBlockedUsers(FQueryBlockedUsers::Params && Params)
```

AST · строки 264–308

```
266 Объявляет — TOnlineAsyncOpRef<FQueryBlockedUsers> Op = GetJoinableOp<FQueryBlockedUsers>(MoveTemp(Params));
268 Если (Op->IsReady())
270   Возвращает Op->GetHandle()
273 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryBlockedUsers>& Op) { FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (LocalUserId) { MakeMulticastAdapter(this, FriendsInt->OnQueryBlockedPlayersCompleteDelegates, [WeakOp = Op.AsWeak()](const FUniqueNetId& UserId, bool bWasSuccessful, const FString& Error) { if (TSharedPtr<TOnlineAsyncOp<FQueryBlockedUsers>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(Error)); } } }); if (!FriendsInt->QueryBlockedPlayers(*LocalUserId)) { Op.SetError(Errors::Unknown()); } } else { Op.SetError(Errors::InvalidUser()); } }) .Enqueue(GetSerialQueue())
307 Возвращает Op->GetHandle()
```

<a id="sym-548984"></a>

## UE::Online::FSocialOSSAdapter::QueryBlockedUsers::__anon3cfde2b80902

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 274 · function

```
UE::Online::FSocialOSSAdapter::QueryBlockedUsers::__anon3cfde2b80902(TOnlineAsyncOp<FQueryBlockedUsers>& Op)
```

Лямбда AST · строки 274–304

```
273 Захват лямбды — [this]
275 Объявляет — FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
277 Если (LocalUserId)
279   Вызывает MakeMulticastAdapter(this, FriendsInt->OnQueryBlockedPlayersCompleteDelegates, [WeakOp = Op.AsWeak()](const FUniqueNetId& UserId, bool bWasSuccessful, const FString& Error) { if (TSharedPtr<TOnlineAsyncOp<FQueryBlockedUsers>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(Error)); } } })
295   Если (!FriendsInt->QueryBlockedPlayers(*LocalUserId))
297     Вызывает Op.SetError(Errors::Unknown())
300 Иначе
302   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-548985"></a>

## UE::Online::FSocialOSSAdapter::QueryBlockedUsers::__anon3cfde2b80902::__anon3cfde2b80a02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 281 · function

```
UE::Online::FSocialOSSAdapter::QueryBlockedUsers::__anon3cfde2b80902::__anon3cfde2b80a02(const FUniqueNetId& UserId, bool bWasSuccessful, const FString& Error)
```

Лямбда AST · строки 281–293

```
280 Захват лямбды — [WeakOp = Op.AsWeak()]
282 Если (TSharedPtr<TOnlineAsyncOp<FQueryBlockedUsers>> PinnedOp = WeakOp.Pin())
284   Если (bWasSuccessful)
286     Вызывает PinnedOp->SetResult({})
288   Иначе
290     Вызывает PinnedOp->SetError(Errors::FromOssErrorCode(Error))
```

<a id="sym-548986"></a>

## UE::Online::FSocialOSSAdapter::GetBlockedUsers

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 310 · function

```
TOnlineResult<FGetBlockedUsers> UE::Online::FSocialOSSAdapter::GetBlockedUsers(FGetBlockedUsers::Params && Params)
```

AST · строки 310–336

```
312 Объявляет — FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Params.LocalAccountId);
314 Если (LocalUserId)
316   Объявляет — FGetBlockedUsers::Result Result;
317   Объявляет — TArray<TSharedRef<FOnlineBlockedPlayer>> BlockedPlayers;
318   Если (FriendsInt->GetBlockedPlayers(*LocalUserId, BlockedPlayers))
320     Вызывает Result.BlockedUsers.Reserve(BlockedPlayers.Num())
321     Перебор — for (TSharedRef<FOnlineBlockedPlayer> BlockedPlayer : BlockedPlayers)
323       Вызывает Result.BlockedUsers.Emplace(Auth->GetAccountId(BlockedPlayer->GetUserId()))
325     Возвращает TOnlineResult<FGetBlockedUsers>(Result)
327   Иначе
329     Возвращает TOnlineResult<FGetBlockedUsers>(Errors::InvalidUser())
332 Иначе
334   Возвращает TOnlineResult<FGetBlockedUsers>(Errors::InvalidUser())
```

<a id="sym-548987"></a>

## UE::Online::FSocialOSSAdapter::BlockUser

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 338 · function

```
TOnlineAsyncOpHandle<FBlockUser> UE::Online::FSocialOSSAdapter::BlockUser(FBlockUser::Params && Params)
```

AST · строки 338–378

```
340 Объявляет — TOnlineAsyncOpRef<FBlockUser> Op = GetOp<FBlockUser>(MoveTemp(Params));
342 Вызывает Op->Then([this](TOnlineAsyncOp<FBlockUser>& Op) { int LocalPlayerNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId); FUniqueNetIdPtr TargetAccountId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId); if (LocalPlayerNum != INDEX_NONE && TargetAccountId) { MakeMulticastAdapter(this, FriendsInt->OnBlockedPlayerCompleteDelegates[LocalPlayerNum], [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UniqueId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FBlockUser>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } }); if (!FriendsInt->BlockPlayer(LocalPlayerNum, *TargetAccountId)) { Op.SetError(Errors::Unknown()); } } else { Op.SetError(Errors::InvalidParams()); } }) .Enqueue(GetSerialQueue())
377 Возвращает Op->GetHandle()
```

<a id="sym-548988"></a>

## UE::Online::FSocialOSSAdapter::BlockUser::__anon3cfde2b80b02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 343 · function

```
UE::Online::FSocialOSSAdapter::BlockUser::__anon3cfde2b80b02(TOnlineAsyncOp<FBlockUser>& Op)
```

Лямбда AST · строки 343–374

```
342 Захват лямбды — [this]
344 Объявляет — int LocalPlayerNum = Auth->GetLocalUserNum(Op.GetParams().LocalAccountId);
345 Объявляет — FUniqueNetIdPtr TargetAccountId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId);
347 Если (LocalPlayerNum != INDEX_NONE && TargetAccountId)
349   Вызывает MakeMulticastAdapter(this, FriendsInt->OnBlockedPlayerCompleteDelegates[LocalPlayerNum], [WeakOp = Op.AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UniqueId, const FString& ListName, const FString& ErrorStr) { if (TSharedPtr<TOnlineAsyncOp<FBlockUser>> PinnedOp = WeakOp.Pin()) { if (bWasSuccessful) { PinnedOp->SetResult({}); } else { PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr)); } } })
365   Если (!FriendsInt->BlockPlayer(LocalPlayerNum, *TargetAccountId))
367     Вызывает Op.SetError(Errors::Unknown())
370 Иначе
372   Вызывает Op.SetError(Errors::InvalidParams())
```

<a id="sym-548989"></a>

## UE::Online::FSocialOSSAdapter::BlockUser::__anon3cfde2b80b02::__anon3cfde2b80c02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 351 · function

```
UE::Online::FSocialOSSAdapter::BlockUser::__anon3cfde2b80b02::__anon3cfde2b80c02(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UniqueId, const FString& ListName, const FString& ErrorStr)
```

Лямбда AST · строки 351–363

```
350 Захват лямбды — [WeakOp = Op.AsWeak()]
352 Если (TSharedPtr<TOnlineAsyncOp<FBlockUser>> PinnedOp = WeakOp.Pin())
354   Если (bWasSuccessful)
356     Вызывает PinnedOp->SetResult({})
358   Иначе
360     Вызывает PinnedOp->SetError(Errors::FromOssErrorCode(ErrorStr))
```

<a id="sym-548990"></a>

## UE::Online::FSocialOSSAdapter::GetAccountId

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 380 · function

```
FAccountId UE::Online::FSocialOSSAdapter::GetAccountId(int32 LocalUserNum)
```

AST · строки 380–388

```
382 Объявляет — FUniqueNetIdPtr UniqueNetId = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem().GetIdentityInterface()->GetUniquePlayerId(LocalUserNum);
383 Если (!UniqueNetId)
385   Возвращает FAccountId()
387 Возвращает Auth->GetAccountId(UniqueNetId.ToSharedRef())
```

<a id="sym-548991"></a>

## UE::Online::FSocialOSSAdapter::OnFriendsChanged

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 390 · function

```
void UE::Online::FSocialOSSAdapter::OnFriendsChanged()
```

AST · строки 390–439

```
393 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < MAX_LOCAL_PLAYERS; ++LocalUserNum)
395   Объявляет — FAccountId LocalAccountId = GetAccountId(LocalUserNum);
396   Если (!LocalAccountId.IsValid())
398     Переходит к следующей итерации — continue;
401   Объявляет — TArray<TSharedRef<FOnlineFriend>> OSSFriends;
402   Если (FriendsInt->GetFriendsList(LocalUserNum, FString(), OSSFriends))
404     Объявляет — TMap<FAccountId, ERelationship>& FriendRelationships = Friends.FindOrAdd(LocalAccountId);
405     Объявляет — TMap<FAccountId, ERelationship> NewFriendRelationships;
406     Перебор — for (TSharedRef<FOnlineFriend>& Friend : OSSFriends)
408       Объявляет — FAccountId FriendId = Auth->GetAccountId(Friend->GetUserId());
409       Объявляет — ERelationship Relationship = InviteStatusToRelationship(Friend->GetInviteStatus());
410       Вызывает NewFriendRelationships.Emplace(FriendId, Relationship)
412       Если (ERelationship* OldRelationship = FriendRelationships.Find(FriendId))
414         Если (Relationship != *OldRelationship)
417           Вызывает BroadcastRelationshipUpdated(LocalAccountId, FriendId, *OldRelationship, Relationship)
420       Иначе
423         Вызывает BroadcastRelationshipUpdated(LocalAccountId, FriendId, ERelationship::NotFriend, Relationship)
427     Перебор — for (TPair<FAccountId, ERelationship> FriendRelationship : FriendRelationships)
429       Если (!NewFriendRelationships.Contains(FriendRelationship.Key))
432         Вызывает BroadcastRelationshipUpdated(LocalAccountId, FriendRelationship.Key, FriendRelationship.Value, ERelationship::NotFriend)
436     Записывает в FriendRelationships значение MoveTemp(NewFriendRelationships)
```

<a id="sym-548992"></a>

## UE::Online::FSocialOSSAdapter::OnBlockListChanged

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/SocialOSSAdapter.cpp, строка 441 · function

```
void UE::Online::FSocialOSSAdapter::OnBlockListChanged(int32 LocalUserNum,const FString & ListName)
```

AST · строки 441–482

```
444 Объявляет — FAccountId LocalAccountId = GetAccountId(LocalUserNum);
445 Если (!LocalAccountId.IsValid())
447   Завершает вызов без значения
450 Объявляет — FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(LocalAccountId);
451 Если (!UniqueNetId)
453   Завершает вызов без значения
456 Объявляет — TSet<FAccountId>& OldBlockedUsers = BlockedUsers.FindOrAdd(LocalAccountId);
457 Объявляет — TSet<FAccountId> NewBlockedUsers;
458 Объявляет — TArray<TSharedRef<FOnlineBlockedPlayer>> BlockedPlayers;
459 Если (FriendsInt->GetBlockedPlayers(*UniqueNetId, BlockedPlayers))
461   Перебор — for (const TSharedRef<FOnlineBlockedPlayer>& BlockedPlayer : BlockedPlayers)
463     Объявляет — FAccountId BlockedUserId = Auth->GetAccountId(BlockedPlayer->GetUserId());
464     Если (!OldBlockedUsers.Contains(BlockedUserId))
467       Вызывает BroadcastRelationshipUpdated(LocalAccountId, BlockedUserId, ERelationship::NotFriend, ERelationship::Blocked)
471   Перебор — for (const FAccountId& BlockedUserId : OldBlockedUsers)
473     Если (!NewBlockedUsers.Contains(BlockedUserId))
476       Вызывает BroadcastRelationshipUpdated(LocalAccountId, BlockedUserId, ERelationship::Blocked, ERelationship::NotFriend)
481 Записывает в OldBlockedUsers значение MoveTemp(NewBlockedUsers)
```

<a id="sym-548993"></a>

## UE::Online::FStatsOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 18 · function

```
void UE::Online::FStatsOSSAdapter::PostInitialize()
```

AST · строки 18–24

```
20 Вызывает Super::PostInitialize()
22 Записывает в Auth значение Services.Get<FAuthOSSAdapter>()
23 Записывает в StatsInterface значение static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem().GetStatsInterface()
```

<a id="sym-548994"></a>

## UE::Online::FStatsOSSAdapter::ConvertStatValueV2ToStatUpdateV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 26 · function

```
void UE::Online::FStatsOSSAdapter::ConvertStatValueV2ToStatUpdateV1(const FString & StatName,const FStatValue & StatValue,FOnlineStatUpdate & OutOnlineStatUpdate)
```

AST · строки 26–69

```
28 Объявляет — FOnlineStatValue OnlineStatValue;
30 Если (StatValue.VariantData.IsType<double>())
32   Вызывает OnlineStatValue.SetValue(StatValue.GetDouble())
34 Иначе
34   Если (StatValue.VariantData.IsType<int64>())
36     Вызывает OnlineStatValue.SetValue(StatValue.GetInt64())
38   Иначе
38     Если (StatValue.VariantData.IsType<bool>())
40       Вызывает OnlineStatValue.SetValue(StatValue.GetBoolean())
42     Иначе
42       Если (StatValue.VariantData.IsType<FString>())
44         Вызывает OnlineStatValue.SetValue(StatValue.GetString())
46       Иначе
48         Вызывает ensureMsgf(false, TEXT("Can't convert stat value!"))
51 Объявляет — FOnlineStatUpdate::EOnlineStatModificationType OnlineStatModificationType = FOnlineStatUpdate::EOnlineStatModificationType::Unknown;
53 Если (FStatDefinition* StatDefinition = StatDefinitions.Find(StatName))
55   Выбор ветви — switch (StatDefinition->ModifyMethod)
57     Ветка EStatModifyMethod::Sum
57       Записывает в OnlineStatModificationType значение FOnlineStatUpdate::EOnlineStatModificationType::Sum
57       Выходит из ближайшего цикла или switch — break;
58     Ветка EStatModifyMethod::Set
58       Записывает в OnlineStatModificationType значение FOnlineStatUpdate::EOnlineStatModificationType::Set
58       Выходит из ближайшего цикла или switch — break;
59     Ветка EStatModifyMethod::Largest
59       Записывает в OnlineStatModificationType значение FOnlineStatUpdate::EOnlineStatModificationType::Largest
59       Выходит из ближайшего цикла или switch — break;
60     Ветка EStatModifyMethod::Smallest
60       Записывает в OnlineStatModificationType значение FOnlineStatUpdate::EOnlineStatModificationType::Smallest
60       Выходит из ближайшего цикла или switch — break;
63 Иначе
65   Вызывает UE_LOGF(LogOnlineServices, Warning, "Can't find stat definition %ls", *StatName)
68 Вызывает OutOnlineStatUpdate.Set(OnlineStatValue, OnlineStatModificationType)
```

<a id="sym-548995"></a>

## UE::Online::FStatsOSSAdapter::ConvertStatValueV1ToStatValueV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 71 · function

```
void UE::Online::FStatsOSSAdapter::ConvertStatValueV1ToStatValueV2(const FOnlineStatValue & OnlineStatValue,FStatValue & OutStatValue)
```

AST · строки 71–83

```
73 Выбор ветви — switch (OnlineStatValue.GetType())
75   Ветка EOnlineKeyValuePairDataType::String
75     Вызывает OnlineStatValue.GetValue(OutStatValue.VariantData.Get<FString>())
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EOnlineKeyValuePairDataType::Bool
76     Вызывает OnlineStatValue.GetValue(OutStatValue.VariantData.Get<bool>())
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EOnlineKeyValuePairDataType::Double
77     Вызывает OnlineStatValue.GetValue(OutStatValue.VariantData.Get<double>())
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EOnlineKeyValuePairDataType::Int64
78     Вызывает OnlineStatValue.GetValue(OutStatValue.VariantData.Get<int64>())
78     Выходит из ближайшего цикла или switch — break;
79   Ветка default
80     Вызывает ensureMsgf(false, TEXT("Can't convert online stat value!"))
81     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-548996"></a>

## UE::Online::FStatsOSSAdapter::ConvertUpdateUsersStatsV2toV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 85 · function

```
FOnlineError UE::Online::FStatsOSSAdapter::ConvertUpdateUsersStatsV2toV1(const TArray<FUserStats> & UpdateUsersStats,TArray<FOnlineStatsUserUpdatedStats> & OutUpdateUserStatsV1)
```

AST · строки 85–107

```
87 Перебор — for (const FUserStats& UserStats : UpdateUsersStats)
89   Объявляет — const FUniqueNetIdPtr UserId = Auth->GetUniqueNetId(UserStats.AccountId);
90   Если (!UserId)
92     Возвращает Errors::InvalidUser()
95   Объявляет — FOnlineStatsUserUpdatedStats OnlineStatsUserUpdatedStats(UserId.ToSharedRef());
96   Перебор — for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats)
98     Объявляет — FOnlineStatUpdate OnlineStatUpdate;
99     Вызывает ConvertStatValueV2ToStatUpdateV1(StatPair.Key, StatPair.Value, OnlineStatUpdate)
100     Вызывает OnlineStatsUserUpdatedStats.Stats.Emplace(StatPair.Key, OnlineStatUpdate)
103   Вызывает OutUpdateUserStatsV1.Emplace(MoveTemp(OnlineStatsUserUpdatedStats))
106 Возвращает Errors::Success()
```

<a id="sym-548997"></a>

## UE::Online::FStatsOSSAdapter::UpdateStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 109 · function

```
TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsOSSAdapter::UpdateStats(FUpdateStats::Params && Params)
```

AST · строки 109–149

```
111 Объявляет — TOnlineAsyncOpRef<FUpdateStats> Op = GetOp<FUpdateStats>(MoveTemp(Params));
113 Вызывает Op->Then([this](TOnlineAsyncOp<FUpdateStats>& Op) { const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return; } TArray<FOnlineStatsUserUpdatedStats> UpdateUserStatsV1; FOnlineError OnlineErrorConvert = ConvertUpdateUsersStatsV2toV1(Op.GetParams().UpdateUsersStats, UpdateUserStatsV1); if (OnlineErrorConvert != Errors::Success()) { Op.SetError(MoveTemp(OnlineErrorConvert)); return; } StatsInterface->UpdateStats(LocalUserId.ToSharedRef(), UpdateUserStatsV1, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](const FOnlineErrorOss& OnlineError) mutable { if (TSharedPtr<TOnlineAsyncOp<FUpdateStats>> PinnedOp = WeakOp.Pin()) { if (!OnlineError.WasSuccessful()) { PinnedOp->SetError(Errors::FromOssError(OnlineError)); return; } PinnedOp->SetResult({}); OnStatsUpdatedEvent.Broadcast(PinnedOp->GetParams()); } })); }) .Enqueue(GetSerialQueue())
148 Возвращает Op->GetHandle()
```

<a id="sym-548998"></a>

## UE::Online::FStatsOSSAdapter::UpdateStats::__anonfa6b3f8c0102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 114 · function

```
UE::Online::FStatsOSSAdapter::UpdateStats::__anonfa6b3f8c0102(TOnlineAsyncOp<FUpdateStats>& Op)
```

Лямбда AST · строки 114–145

```
113 Захват лямбды — [this]
115 Объявляет — const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
116 Если (!LocalUserId)
118   Вызывает Op.SetError(Errors::InvalidUser())
119   Завершает вызов без значения
122 Объявляет — TArray<FOnlineStatsUserUpdatedStats> UpdateUserStatsV1;
123 Объявляет — FOnlineError OnlineErrorConvert = ConvertUpdateUsersStatsV2toV1(Op.GetParams().UpdateUsersStats, UpdateUserStatsV1);
124 Если (OnlineErrorConvert != Errors::Success())
126   Вызывает Op.SetError(MoveTemp(OnlineErrorConvert))
127   Завершает вызов без значения
130 Вызывает StatsInterface->UpdateStats(LocalUserId.ToSharedRef(), UpdateUserStatsV1, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](const FOnlineErrorOss& OnlineError) mutable { if (TSharedPtr<TOnlineAsyncOp<FUpdateStats>> PinnedOp = WeakOp.Pin()) { if (!OnlineError.WasSuccessful()) { PinnedOp->SetError(Errors::FromOssError(OnlineError)); return; } PinnedOp->SetResult({}); OnStatsUpdatedEvent.Broadcast(PinnedOp->GetParams()); } }))
```

<a id="sym-548999"></a>

## UE::Online::FStatsOSSAdapter::UpdateStats::__anonfa6b3f8c0102::__anonfa6b3f8c0202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 131 · function

```
UE::Online::FStatsOSSAdapter::UpdateStats::__anonfa6b3f8c0102::__anonfa6b3f8c0202(const FOnlineErrorOss& OnlineError)
```

Лямбда AST · строки 131–144

```
130 Захват лямбды — [this, WeakOp = Op.AsWeak()]
132 Если (TSharedPtr<TOnlineAsyncOp<FUpdateStats>> PinnedOp = WeakOp.Pin())
134   Если (!OnlineError.WasSuccessful())
136     Вызывает PinnedOp->SetError(Errors::FromOssError(OnlineError))
137     Завершает вызов без значения
140   Вызывает PinnedOp->SetResult({})
142   Вызывает OnStatsUpdatedEvent.Broadcast(PinnedOp->GetParams())
```

<a id="sym-549000"></a>

## UE::Online::FStatsOSSAdapter::QueryStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 151 · function

```
TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsOSSAdapter::QueryStats(FQueryStats::Params && Params)
```

AST · строки 151–196

```
153 Объявляет — TOnlineAsyncOpRef<FQueryStats> Op = GetOp<FQueryStats>(MoveTemp(Params));
155 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryStats>& Op) { const FUniqueNetIdPtr LocalUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); const FUniqueNetIdPtr TargetUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId); if (!LocalUniqueNetId || !TargetUniqueNetId) { Op.SetError(Errors::InvalidUser()); return; } StatsInterface->QueryStats(LocalUniqueNetId.ToSharedRef(), TargetUniqueNetId.ToSharedRef(), *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](const FOnlineErrorOss& OnlineError, const TSharedPtr<const FOnlineStatsUserStats>& QueriedStats) mutable { if (TSharedPtr<TOnlineAsyncOp<FQueryStats>> PinnedOp = WeakOp.Pin()) { if (!OnlineError.WasSuccessful()) { PinnedOp->SetError(Errors::FromOssError(OnlineError)); return; } FQueryStats::Result Result; for (const TPair<FString, FOnlineStatValue>& StatPair : QueriedStats->Stats) { FStatValue StatValue; ConvertStatValueV1ToStatValueV2(StatPair.Value, StatValue); Result.Stats.Emplace(StatPair.Key, MoveTemp(StatValue)); } FUserStats UserStats; UserStats.AccountId = PinnedOp->GetParams().TargetAccountId; UserStats.Stats = Result.Stats; CacheUserStats(UserStats); PinnedOp->SetResult(MoveTemp(Result)); } })); }) .Enqueue(GetSerialQueue())
195 Возвращает Op->GetHandle()
```

