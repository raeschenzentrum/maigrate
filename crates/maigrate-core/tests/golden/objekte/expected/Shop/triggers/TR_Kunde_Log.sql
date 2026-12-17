-- Quelle: Shop.dbo.TR_Kunde_Log (Shop/Trigger/Trigger.sql:3)
-- Trigger
-- Hinweis: Teradata kennt ein Ereignis je Trigger: 2 Trigger mit Endung _I, _U, _D
REPLACE TRIGGER Shop.TR_Kunde_Log_I AFTER INSERT ON Shop.Kunde REFERENCING NEW TABLE AS inserted FOR EACH STATEMENT (INSERT INTO Shop.Kunde_Log (KundeId, Aktion, Name_Alt)
SELECT i.KundeId, 'S', NULL FROM inserted AS i;);
REPLACE TRIGGER Shop.TR_Kunde_Log_U AFTER UPDATE ON Shop.Kunde REFERENCING OLD TABLE AS deleted NEW TABLE AS inserted FOR EACH STATEMENT (INSERT INTO Shop.Kunde_Log (KundeId, Aktion, Name_Alt)
SELECT i.KundeId, 'S', NULL FROM inserted AS i;);
