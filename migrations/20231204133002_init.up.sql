-- Add up migration script here
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS organization_details (
	  id VARCHAR(255),
	  name VARCHAR(255) NOT NULL,
	  subdomain VARCHAR(255) NOT NULL,
	  user_pool_id VARCHAR(255),
	  user_pool_client_id VARCHAR(255),
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);

CREATE TABLE IF NOT EXISTS organization_goals(
	  id VARCHAR(255),
	  name VARCHAR(255) NOT NULL,
	  description VARCHAR(1024) NOT NULL,
	  status INT NOT NULL,
      organization_id VARCHAR(255) NOT NULL,		
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);


CREATE TABLE IF NOT EXISTS roles(
	  id VARCHAR(64),
	  name VARCHAR(255) NOT NULL,
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);


CREATE TABLE IF NOT EXISTS positions(
	  id VARCHAR(64),
	  name VARCHAR(255) NOT NULL,
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
      PRIMARY KEY(id)
);

CREATE TABLE IF NOT EXISTS users (
	  id VARCHAR DEFAULT (uuid_generate_v4()),
	  firstname VARCHAR(255) NOT NULL,
	  lastname VARCHAR(255) NOT NULL,
	  email VARCHAR(255) NOT NULL,
	  password VARCHAR(255) NOT NULL,
	  role_id VARCHAR(64) NOT NULL,
	  title VARCHAR(255),
	  manager_id VARCHAR(255),
	  organization_id VARCHAR(255) NOT NULL,
	  position_id VARCHAR(255),
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);


CREATE TABLE IF NOT EXISTS projects (
	  id VARCHAR(255),
	  name VARCHAR(255) NOT NULL,
	  description VARCHAR(1024),
	  size INT NOT NULL,
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);

CREATE TABLE IF NOT EXISTS project_reviews (
	  id VARCHAR(255),
	  submitted_by VARCHAR(255) NOT NULL,
	  status VARCHAR(255) NOT NULL, 
	--   schema_id VARCHAR(255) NOT NULL,
	  responses JSONB NOT NULL,
	  original_review_id VARCHAR(255),
	  project_id VARCHAR(255) NOT NULL,
	  organization_id VARCHAR(255),
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  submitted_at TIMESTAMP,
	  PRIMARY KEY(id)
);


CREATE TABLE IF NOT EXISTS project_review_scores (
      id VARCHAR(255),
      user_id VARCHAR(255) NOT NULL,
	  employee_review_id VARCHAR(255) NOT NULL,
	  manager_review_id VARCHAR(255) NOT NULL,
	  score FLOAT NOT NULL,
	  project_size INT NOT NULL,
	  organization_id VARCHAR(255) NOT NULL,
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);

CREATE TABLE IF NOT EXISTS compensation (
      id VARCHAR(255),
	  user_id VARCHAR(255) NOT NULL,
	  organization_id VARCHAR(255) NOT NULL,
	  base_pay INT NOT NULL,
	  variable_pay INT,
	  target_commissions INT,
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);


CREATE TABLE IF NOT EXISTS employees (
	  id VARCHAR(255),
	  firstname VARCHAR(255) NOT NULL,
	  lastname VARCHAR(255) NOT NULL,
	  employee_hiredate TIMESTAMP,
	  PRIMARY KEY(id)
);


CREATE TABLE IF NOT EXISTS paybands (
      id VARCHAR(255),
	  organization_id VARCHAR(255) NOT NULL,
	  high INT NOT NULL,
	  mid INT NOT NULL,
	  low INT NOT NULL,
      position_id VARCHAR(255) NOT NULL,
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);

CREATE TABLE IF NOT EXISTS employee_scores (
	  id VARCHAR(255),
      organization_id VARCHAR(255) NOT NULL,
	  employee_id VARCHAR(255) NOT NULL,
	  score FLOAT NOT NULL,
	  replaceability_score FLOAT,
	  updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	  PRIMARY KEY(id)
);