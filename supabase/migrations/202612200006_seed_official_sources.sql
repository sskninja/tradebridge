-- Verified official source documents & EU-India FTA legal status (no fabricated tariff rates)

insert into public.source_documents (id, title, authority, url, publication_date, verification_status)
values
  (
    '11111111-1111-4111-8111-111111111101',
    'EU-India Free Trade Agreement - Published Texts and Annexes',
    'European Commission (DG Trade)',
    'https://policy.trade.ec.europa.eu/eu-trade-relationships-country-and-region/countries-and-regions/india/eu-india-agreements/text-agreements_en',
    '2026-12-16',
    'PARTIALLY_VERIFIED'
  ),
  (
    '11111111-1111-4111-8111-111111111102',
    'India-EU Free Trade Agreement - Frequently Asked Questions',
    'Press Information Bureau (PIB), Government of India',
    'https://www.pib.gov.in/FaqDetails.aspx?id=161115&NoteId=161115&ModuleId=4&reg=48&lang=2',
    '2026-12-16',
    'PARTIALLY_VERIFIED'
  ),
  (
    '11111111-1111-4111-8111-111111111103',
    'EU Council Treaty / Agreement Status (ID 2026023)',
    'Council of the European Union',
    'https://www.consilium.europa.eu/en/documents/treaties-agreements/agreement/?docLanguage=en&id=2026023',
    '2026-12-16',
    'PARTIALLY_VERIFIED'
  )
on conflict (id) do nothing;

insert into public.fta_status_versions (agreement_code, legal_status, effective_from, source_document_id, notes)
values (
  'EU_INDIA_FTA',
  'SIGNED',
  '2026-12-16',
  '11111111-1111-4111-8111-111111111103',
  'Signed in Brussels on 2026-12-16 after EU Council authorization on 2026-12-09. Exact provisional application effective date pending Official Journal verification.'
)
on conflict do nothing;
