# application-onboarding Specification

## Purpose

Defines the first-run introduction for Better Rich Presence and explains the built-in Discord Application ID and the optional personal Application ID setup.

## Requirements

### Requirement: First-run guide for new installations

The application SHALL display a first-run guide when a fresh installation has no saved settings and SHALL persist completion when the user finishes or skips the guide.

#### Scenario: Fresh installation

- **WHEN** the application starts without a saved settings object
- **THEN** the guide is displayed after settings finish loading
- **AND** Desktop Mode remains selected

#### Scenario: Existing installation upgraded

- **WHEN** the application loads a valid settings object created by a version that predates the onboarding flag
- **THEN** onboarding is treated as already completed
- **AND** the guide is not displayed

#### Scenario: Guide completed

- **WHEN** the user finishes the guide
- **THEN** the completion flag is saved with the existing settings
- **AND** the guide is not displayed on the next launch

#### Scenario: Guide skipped

- **WHEN** the user chooses to skip the guide
- **THEN** the completion flag is saved
- **AND** the user can continue using the application without completing optional setup steps

### Requirement: Explain the desktop connection

The guide SHALL explain that the current integration publishes activity through the locally running Discord Desktop client.

#### Scenario: Discord setup information

- **WHEN** the user views the Discord connection step
- **THEN** the guide explains that Discord Desktop must be running and signed in
- **AND** it does not ask for the user's Discord password, Bot Token, Client Secret, or account token

### Requirement: Explain the built-in Application ID

The guide SHALL explain that official releases are already configured with the project's built-in Discord Application ID and do not require the user to create a Discord Developer Portal application.

#### Scenario: Official release onboarding

- **WHEN** the user views the Application ID step in an official release
- **THEN** the built-in ID is described as the default
- **AND** the user can continue without opening Developer Portal or entering an ID

### Requirement: Explain optional personal Application ID

The guide SHALL explain that users may optionally configure an Application ID they own in Settings.

#### Scenario: User wants a personal ID

- **WHEN** the user chooses to learn about a personal Application ID
- **THEN** the guide explains how to create or select an application in Discord Developer Portal
- **AND** directs the user to General Information → Application ID
- **AND** explains that the ID is entered under Settings → Discord → Use my own Discord Application ID

#### Scenario: Personal ID credentials

- **WHEN** the guide describes the required value
- **THEN** it requests only the numeric Application ID
- **AND** explicitly does not request a Bot Token, Client Secret, password, or account token

### Requirement: Onboarding does not configure Browser Mode

The first-run guide SHALL leave Desktop Mode selected and SHALL NOT require or initiate browser extension installation.

#### Scenario: First run ends

- **WHEN** the user completes or skips onboarding
- **THEN** the main application opens in Desktop Mode
- **AND** Browser Mode remains an independent, optional choice
