import { z } from 'zod'

import type { Requirement } from '@/components/form/RequirementList'

const MAX_NODE_NAME_LENGTH = 64
const NODE_NAME_CHARACTERS = /^[A-Za-z0-9_-]+$/
const MIN_PASSPHRASE_LENGTH = 15
const MAX_PASSPHRASE_LENGTH = 1024

function hasNodeNameLength(nodeName: string): boolean {
  return nodeName.length >= 1 && nodeName.length <= MAX_NODE_NAME_LENGTH
}

function hasNodeNameCharacters(nodeName: string): boolean {
  return NODE_NAME_CHARACTERS.test(nodeName)
}

const nodeNameSchema = z
  .string()
  .refine(hasNodeNameLength, `Use 1 to ${MAX_NODE_NAME_LENGTH} characters`)
  .refine(hasNodeNameCharacters, 'Use only letters, digits, - and _')

function countCharacters(passphrase: string): number {
  return [...passphrase.normalize('NFC')].length
}

function hasMinimumLength(passphrase: string): boolean {
  return countCharacters(passphrase) >= MIN_PASSPHRASE_LENGTH
}

function passphrasesMatch(passphrase: string, confirmation: string): boolean {
  return passphrase !== '' && passphrase === confirmation
}

const newPassphraseSchema = z
  .object({
    passphrase: z
      .string()
      .refine(
        hasMinimumLength,
        `Use at least ${MIN_PASSPHRASE_LENGTH} characters`,
      )
      .refine(
        (passphrase) => countCharacters(passphrase) <= MAX_PASSPHRASE_LENGTH,
        `Use at most ${MAX_PASSPHRASE_LENGTH} characters`,
      ),
    confirmation: z.string(),
  })
  .refine(
    (newPassphrase) =>
      passphrasesMatch(newPassphrase.passphrase, newPassphrase.confirmation),
    'The passphrases do not match',
  )

export function checkNodeNameRequirements(nodeName: string): Requirement[] {
  return [
    {
      label: `1 to ${MAX_NODE_NAME_LENGTH} characters`,
      isMet: hasNodeNameLength(nodeName),
    },
    {
      label: 'Only letters, digits, - and _',
      isMet: hasNodeNameCharacters(nodeName),
    },
  ]
}

export function validateNodeName(nodeName: string): string | undefined {
  const validationResult = nodeNameSchema.safeParse(nodeName)
  return validationResult.success
    ? undefined
    : validationResult.error.issues[0]?.message
}

export function checkPassphraseRequirements(passphrase: string): Requirement[] {
  return [
    {
      label: `At least ${MIN_PASSPHRASE_LENGTH} characters`,
      isMet: hasMinimumLength(passphrase),
    },
  ]
}

export function checkConfirmationRequirements(
  passphrase: string,
  confirmation: string,
): Requirement[] {
  return [
    {
      label: 'Matches the passphrase above',
      isMet: passphrasesMatch(passphrase, confirmation),
    },
  ]
}

export function validateNewPassphrase(
  passphrase: string,
  confirmation: string,
): string | undefined {
  const validationResult = newPassphraseSchema.safeParse({
    passphrase,
    confirmation,
  })
  return validationResult.success
    ? undefined
    : validationResult.error.issues[0]?.message
}
